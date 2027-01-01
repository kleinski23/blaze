"""Build the modular people: one body and rig, dressed from a wardrobe of swappable parts.

The style is a cel-shaded chibi: a big round head, chunky layered hair, drawn-on eyes, rounded
clothes and a dark ink line. The ink is a second, inside-out skin on every part, so any renderer
shows it without a special shader.

Every part is made around the game's existing Mixamo skeleton, so all of its clips and tools work
unchanged. To add one, write a function, decorate it with @part("slot.name"), and name it in
assets/farm/people/cast.json. Parts are coloured by material name, and each character in cast.json
picks its own colours.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py
    ... -- --preview DIR [ID...]     also renders those characters, or all of them, to DIR
    ... -- --only-preview DIR [ID...]     renders without rebuilding the models
    ... -- --only-preview DIR ID... --club CLUB     shows players in the strip of another club
    ... -- --player    only rebuilds the farmer
    ... -- --store     only rebuilds the clothes the store sells, after a change to its catalog.json
    ... -- --football     only rebuilds the footballers' kit and moves
    ... -- --stances     only rebuilds how the villagers stand and wave
    ... -- --creator     only renders the pictures of the choices in creator.json
    ... -- --sheet DIR     only renders the design sheet, and its pieces, to DIR
"""
import json
import random
import struct
import sys
from math import asin, atan2, cos, degrees, pi, radians, sin
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.interpolate import poly_3d_calc
from mathutils.geometry import delaunay_2d_cdt

sys.path.append(str(Path(__file__).parent))
import football
import stances

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets/farm"
OUT = ASSETS / "people"
CAST = json.loads((OUT / "cast.json").read_text(encoding="utf-8"))


def kitted(look, clubs):
    """A player of a club puts on its shirt, their number and boots. `kitted` in villagers.rs does the same."""
    if "club" not in look:
        return look
    club = clubs[look["club"]]
    keeper = look["number"] == "1"
    worn = ["top.keeper", "extra.keepers"] if keeper else [*club["parts"], "number." + look["number"]]
    colors = {**club["colors"], **(club["keeper"] if keeper else {}), **look["colors"]}
    return {**look, "parts": [*look["parts"], *worn, "bottom.kit", "shoes.cleats"], "colors": colors}


def squads():
    """Everybody in each club's strip, club by club, as the portraits and the match have them."""
    everyone = {look["id"]: look for look in [*CAST["villagers"], *CAST["footballers"]]}
    left_home = ("extra.football", "extra.medal")
    return [(name, kitted({**everyone[who], "club": name, "parts": [p for p in everyone[who]["parts"] if p not in left_home]}, CAST["clubs"]))
            for name, club in CAST["clubs"].items() for who in club["squad"]]


SQUADS = squads()
if "--club" in sys.argv:
    for _look in CAST["villagers"]:
        if "club" in _look:
            _look["club"] = sys.argv[sys.argv.index("--club") + 1]
CAST["villagers"] = [kitted(look, CAST["clubs"]) for look in CAST["villagers"]]
# What a player can choose for their farmer.
CREATOR = json.loads((OUT / "creator.json").read_text(encoding="utf-8"))
# The choices that still show under a football shirt.
FACES_OF_PLAYERS = ("head", "eyes", "brows", "nose", "mouth", "cheeks", "glasses", "hair", "beard")
VILLAGER_CLIPS = ("idle", "walk")
PARTS = {}
# How far the ink skin stands off the part it outlines, in metres.
INK, FINE = 0.0062, 0.0035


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


def curve(points, count=8):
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


class Mesh:
    """Vertices with bone weights, a painted tone and an ink width; faces with a material name."""

    def __init__(self):
        self.verts, self.weights, self.tones, self.inks = [], [], [], []
        self.faces, self.paints = [], []
        # Texture places, for the few vertices that have them.
        self.uvs = {}

    def add(self, verts, faces, weights, paint, tone=1.0, ink=INK, uv=None):
        """`weights` and `tone` are one value, a list per vertex, or a function of the point."""
        base = len(self.verts)
        for i, point in enumerate(verts):
            point = Vector(point)
            self.verts.append(point)
            for given, into in ((weights, self.weights), (tone, self.tones)):
                into.append(given(point) if callable(given)
                            else given[i] if isinstance(given, list) else given)
            self.inks.append(ink[i] if isinstance(ink, list) else ink)
        self.uvs.update({base + i: tuple(place) for i, place in enumerate(() if uv is None else uv)})
        for face in faces:
            self.faces.append([base + i for i in face])
            self.paints.append(paint)

    def loft(self, rings, paint, closed=True, ends=(False, False), tone=1.0, ink=INK):
        """`rings` is a list of (points, weights); neighbouring rings are stitched."""
        verts, weights, tones, faces = [], [], [], []
        count = len(rings[0][0])
        for r, (points, blend) in enumerate(rings):
            verts += points
            weights += [blend(p) if callable(blend) else blend for p in points]
            shade = tone[r] if isinstance(tone, list) else tone
            tones += [shade(p) if callable(shade) else shade for p in points]
        for r in range(len(rings) - 1):
            for k in range(count if closed else count - 1):
                a, b = r * count + k, r * count + (k + 1) % count
                faces.append((a, b, b + count, a + count))
        if ends[0]:
            faces.append(tuple(range(count)))
        if ends[1]:
            faces.append(tuple(range(len(verts) - count, len(verts))))
        self.add(verts, faces, weights, paint, tones, ink)

    def tube(self, path, radii, weights, paint, sides=14, ends=(True, True), tone=1.0, ink=INK,
             across=(1, 0, 0)):
        """A round limb through `path`; each radius is one number or (across, deep)."""
        rings = []
        path = [Vector(p) for p in path]
        u = Vector(across).normalized()
        if abs((path[1] - path[0]).normalized().dot(u)) > 0.8:
            u = Vector((0, 0, 1))
        for i, at_ in enumerate(path):
            along = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
            # Carried on from the ring before, so the tube never twists.
            u = u - along * along.dot(u)
            u = u.normalized() if u.length > 1e-4 else along.orthogonal().normalized()
            v = along.cross(u)
            rx, ry = radii[i] if isinstance(radii[i], tuple) else (radii[i], radii[i])
            rings.append(([at_ + u * (rx * cos(k / sides * 2 * pi)) + v * (ry * sin(k / sides * 2 * pi))
                           for k in range(sides)],
                          weights[i] if isinstance(weights, list) else weights))
        self.loft(rings, paint, ends=ends, tone=tone, ink=ink)

    def ball(self, center, size, weights, paint, rotation=None, sides=12, rows=7, tone=1.0, ink=INK, base=-90):
        """`base` is the latitude it starts from: above -90 the hidden underside is left open."""
        center, rotation = Vector(center), rotation or Matrix.Identity(3)
        size = size if isinstance(size, tuple) else (size,) * 3
        rings = []
        for r in range(rows + 1):
            lat = mix(radians(max(base, -85)), radians(85), r / rows)
            rings.append(([center + rotation @ Vector((size[0] * cos(lat) * cos(k / sides * 2 * pi),
                                                       size[1] * cos(lat) * sin(k / sides * 2 * pi),
                                                       size[2] * sin(lat)))
                           for k in range(sides)], weights))
        self.loft(rings, paint, ends=(base <= -90, True), tone=tone, ink=ink)

    def box(self, center, size, weights, paint, rotation=None, soft=0.35, tone=1.0, ink=FINE):
        """A cushion-edged block; `size` is half extents."""
        center, rotation = Vector(center), rotation or Matrix.Identity(3)
        edge = min(size) * soft
        rings = []
        for z, inset in ((-1, edge), (-1, 0), (1, 0), (1, edge)):
            lift = size[2] * z - (edge * z if inset == 0 else 0)
            x, y, c = size[0] - inset, size[1] - inset, edge
            flat = [(x - c, y), (x, y - c), (x, -y + c), (x - c, -y),
                    (-x + c, -y), (-x, -y + c), (-x, y - c), (-x + c, y)]
            rings.append(([center + rotation @ Vector((p, q, lift)) for p, q in flat], weights))
        self.loft(rings, paint, ends=(True, True), tone=tone, ink=ink)

    def fuse(self, shapes, paint, voxel=0.011, rounds=6, faces=2600, tone=1.0, ink=INK, ease=3, crumple=None):
        """Melts the overlapping closed shapes of another Mesh into one smooth skin; `crumple(point)` then pushes folds in it.
        Gives the skin as a Cloth."""
        data = bpy.data.meshes.new("fuse")
        data.from_pydata(shapes.verts, [], shapes.faces)
        fix = bmesh.new()
        fix.from_mesh(data)
        bmesh.ops.recalc_face_normals(fix, faces=fix.faces)
        fix.to_mesh(data)
        fix.free()
        obj = bpy.data.objects.new("fuse", data)
        bpy.context.scene.collection.objects.link(obj)
        melt = obj.modifiers.new("melt", "REMESH")
        melt.mode, melt.voxel_size = "VOXEL", voxel
        calm = obj.modifiers.new("calm", "SMOOTH")
        calm.factor, calm.iterations = 0.5, rounds
        bpy.context.view_layer.update()
        dense = len(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.polygons) * 2
        thin = obj.modifiers.new("thin", "DECIMATE")
        thin.ratio = min(1.0, faces / max(dense, 1))
        bpy.context.view_layer.update()
        made = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        verts = [v.co + v.normal * crumple(v.co) if crumple else v.co.copy() for v in made.vertices]
        polygons = [tuple(p.vertices) for p in made.polygons]
        # Each new vertex moves with the nearest piece of what was melted.
        tree = BVHTree.FromPolygons(shapes.verts, shapes.faces)
        weights = []
        for v in verts:
            face = shapes.faces[tree.find_nearest(v)[2]]
            blend = {}
            for i in face:
                near = 1 / ((shapes.verts[i] - v).length + 0.004) ** 2
                for bone, weight in shapes.weights[i].items():
                    blend[bone] = blend.get(bone, 0) + weight * near
            weights.append(blend)
        links = [set() for _ in verts]
        for face in polygons:
            for a, b in zip(face, face[1:] + face[:1]):
                links[a].add(b)
                links[b].add(a)
        # Eased across the joins, so elbows and shoulders bend without a crease.
        for _ in range(ease):
            weights = [self._eased(weights, i, links[i]) for i in range(len(verts))]
        bpy.data.objects.remove(obj, do_unlink=True)
        first = len(self.faces)
        self.add(verts, polygons, weights, paint, tone, ink)
        return Cloth(self, first)

    def cut(self, first, point, normal, where):
        """Slits the faces from `first` on along a plane, wherever `where(middle)` holds, so a stripe has a clean edge."""
        point, normal, made = Vector(point), Vector(normal), {}
        far = {}

        def off(i):
            if i not in far:
                far[i] = (self.verts[i] - point).dot(normal)
                far[i] = far[i] if abs(far[i]) > 1e-6 else 1e-6
            return far[i]

        def between(a, b):
            key = (min(a, b), max(a, b))
            if key not in made:
                f = off(a) / (off(a) - off(b))
                made[key] = len(self.verts)
                self.verts.append(self.verts[a].lerp(self.verts[b], f))
                bones = {*self.weights[a], *self.weights[b]}
                blend = {k: mix(self.weights[a].get(k, 0), self.weights[b].get(k, 0), f) for k in bones}
                self.weights.append(dict(sorted(blend.items(), key=lambda kv: -kv[1])[:4]))
                self.tones.append(mix(self.tones[a], self.tones[b], f))
                self.inks.append(mix(self.inks[a], self.inks[b], f))
            return made[key]
        for n in range(first, len(self.faces)):
            face = self.faces[n]
            if len({off(i) > 0 for i in face}) == 1 or not where(sum((self.verts[i] for i in face), Vector()) / len(face)):
                continue
            above, below = [], []
            for a, b in zip(face, face[1:] + face[:1]):
                (above if off(a) > 0 else below).append(a)
                if (off(a) > 0) != (off(b) > 0):
                    c = between(a, b)
                    above.append(c)
                    below.append(c)
            self.faces[n] = above
            self.faces.append(below)
            self.paints.append(self.paints[n])

    @staticmethod
    def _eased(weights, i, near):
        out = {}
        for j, share in [(i, 1.0), *((j, 1.0 / max(len(near), 1)) for j in near)]:
            total = sum(weights[j].values())
            for bone, weight in weights[j].items():
                out[bone] = out.get(bone, 0) + share * weight / total
        best = sorted(out.items(), key=lambda item: -item[1])[:4]
        return dict(best)


# --- the skeleton -----------------------------------------------------------------------------

BONES = {}
SIDES = ((-1, "Right"), (1, "Left"))


def at(name):
    return BONES[name].copy()


def only(bone):
    return {bone: 1.0}


def both(a, b, share=0.5):
    return {a: 1 - share, b: share}


H = only("Head")

# --- measures ---------------------------------------------------------------------------------

# The skull is one shape for everyone from the cheekbones up, so eyes, hats and hair fit any face, and it tucks in above the nape.
# Columns are height, half width, front, back.
CROWN = [(1.590, .214, -.158, .206), (1.625, .218, -.158, .246), (1.665, .219, -.161, .276), (1.720, .218, -.168, .297), (1.780, .212, -.163, .297), (1.835, .192, -.134, .274), (1.885, .152, -.080, .226), (1.918, .102, -.016, .164), (1.936, .045, .040, .108)]


def jaw(a, b, c, d, e, f):
    """The half widths of a face from the chin to under the cheekbones; the depth is the same for all."""
    return [(1.460, a, -.080, .070), (1.466, b, -.104, .084), (1.479, c, -.124, .100), (1.498, d, -.140, .118), (1.522, e, -.150, .140), (1.553, f, -.155, .170)]


FACES = {"soft": jaw(0.04, 0.082, 0.126, 0.164, 0.191, 0.207), "round": jaw(0.055, 0.102, 0.146, 0.18, 0.202, 0.212), "sharp": jaw(0.026, 0.06, 0.1, 0.142, 0.176, 0.2), "square": jaw(0.07, 0.118, 0.154, 0.18, 0.198, 0.209), "heart": jaw(0.03, 0.068, 0.112, 0.154, 0.187, 0.207)}
# How far the sculpted face reaches at bearings 0, 15 ... 90, up from the chin. Read off Base_Female (VRoid Project, CC0),
# without its nose and eye sockets, and stretched to the heights above.
SCULPT = [(1.460, .059, .058, .055, .050, .044, .038, .034), (1.485, .063, .061, .056, .046, .040, .034, .030), (1.505, .067, .064, .061, .056, .050, .043, .038),
          (1.528, .070, .068, .066, .065, .062, .058, .055), (1.550, .072, .071, .071, .071, .070, .067, .065), (1.580, .073, .072, .073, .074, .074, .071, .070),
          (1.620, .069, .069, .071, .075, .078, .077, .077), (1.665, .067, .068, .071, .075, .081, .083, .084), (1.720, .070, .071, .073, .077, .084, .087, .088),
          (1.780, .075, .074, .076, .080, .086, .089, .090), (1.840, .073, .072, .074, .077, .082, .086, .088), (1.900, .057, .056, .058, .061, .066, .070, .071), (1.940, .036, .036, .037, .039, .043, .047, .048)]
# The ball the hair is laid over: its middle and half sizes.
SKULL, SPAN = Vector((0.0, 0.066, 1.700)), Vector((0.230, 0.238, 0.238))
# height, half width, half depth, centre, bone weights
TORSO = [(0.960, .150, .112, .027, only("Hips")),
         (1.000, .142, .106, .029, both("Hips", "Spine", .4)),
         (1.080, .134, .100, .032, only("Spine")),
         (1.170, .142, .106, .036, only("Spine1")),
         (1.260, .154, .112, .041, both("Spine1", "Spine2", .6)),
         (1.330, .160, .108, .046, only("Spine2")),
         (1.385, .138, .092, .049, only("Spine2")),
         (1.422, .092, .072, .049, only("Spine2")),
         (1.446, .062, .058, .047, both("Spine2", "Neck", .3))]
HIPS = [(0.845, .080, .078, .026), (0.880, .140, .108, .027), (0.930, .170, .126, .027),
        (0.985, .163, .122, .028), (1.035, .150, .113, .030)]
SKIRT = [(0.640, .292, .246, .028), (0.760, .252, .210, .028), (0.880, .208, .168, .028),
         (0.980, .168, .130, .029), (1.045, .148, .112, .030)]
WAIST = 1.030


def table(rows, z):
    """The row of `rows` at height `z`, eased between neighbours."""
    if z <= rows[0][0]:
        return rows[0][1:4]
    for i in range(len(rows) - 1):
        low, high = rows[i], rows[i + 1]
        if z <= high[0]:
            f = (z - low[0]) / (high[0] - low[0])
            before, after = rows[max(i - 1, 0)], rows[min(i + 2, len(rows) - 1)]
            out = []
            for k in (1, 2, 3):
                span = high[0] - low[0]
                m0 = (high[k] - before[k]) / (high[0] - before[0]) * span
                m1 = (after[k] - low[k]) / (after[0] - low[0]) * span
                f2, f3 = f * f, f * f * f
                out.append((2 * f3 - 3 * f2 + 1) * low[k] + (f3 - 2 * f2 + f) * m0
                           + (3 * f2 - 2 * f3) * high[k] + (f3 - f2) * m1)
            return tuple(out)
    return rows[-1][1:4]


def bend(value, soft):
    return abs(value) ** (2 / soft) * (1 if value >= 0 else -1)


def oval(rows, z, angle, grow=0.0, soft=2.3):
    """A point on a squared-off oval cross section; angle 0 is the front, left is positive."""
    rx, ry, cy = table(rows, z)
    return Vector((bend(sin(angle), soft) * (rx + grow), cy - bend(cos(angle), soft) * (ry + grow), z))


def skin_at(angle, z, lift=0.0, face=None):
    """A point on the head at height `z`, `lift` out from the skin: of one face, or clear of them all."""
    sizes = [table(FACES[name] + CROWN, z) for name in ([face] if face else FACES)]
    wide, front, back = max(s[0] for s in sizes), min(s[1] for s in sizes), max(s[2] for s in sizes)
    for low, high in zip(SCULPT, SCULPT[1:]):
        if z <= high[0]:
            break
    f = min(max((z - low[0]) / (high[0] - low[0]), 0), 1)
    reach = [mix(a, b, f) for a, b in zip(low[1:], high[1:])]
    widest = max(r * sin(radians(15 * k)) for k, r in enumerate(reach))
    middle, off = 0.052, turn(angle)
    if off <= pi / 2:
        step = min(int(off / radians(15)), 5)
        r = mix(reach[step], reach[step + 1], off / radians(15) - step)
        x, y = r * sin(off) / widest * wide, middle - r * cos(off) / reach[0] * (middle - front)
    else:
        x, y = reach[6] / widest * wide * sin(off), middle - cos(off) * (back - middle)
    side = 1 if sin(angle) >= 0 else -1
    return Vector((side * (x + lift * sin(off)), y - lift * cos(off), z))


def turn(a):
    """The angle as 0 at the front to pi at the back."""
    return abs((a + pi) % (2 * pi) - pi)


def around(n=32, start=0.0, stop=2 * pi):
    closed = abs(stop - start - 2 * pi) < 1e-5
    return [start + (stop - start) * k / (n if closed else n - 1) for k in range(n)]


def torso_weights(point):
    z = point.z
    for low, high in zip(TORSO, TORSO[1:]):
        if z <= high[0]:
            f = max((z - low[0]) / (high[0] - low[0]), 0)
            return {b: mix(low[4].get(b, 0), high[4].get(b, 0), f) for b in {*low[4], *high[4]}}
    return TORSO[-1][4]


def hang(point):
    """A skirt goes with the hips at the waist and more with each leg toward the hem."""
    loose = smooth((1.02 - point.z) / 0.36) * 0.78
    left = smooth(0.5 + point.x / 0.24)
    return {"Hips": 1 - loose, "LeftUpLeg": loose * left, "RightUpLeg": loose * (1 - left)}


def ring(mesh, center, rx, ry, thick, weights, paint, tilt=None, n=18, tone=1.0, ink=FINE, tall=None):
    """A rolled band around `center`; `tall` stretches it along its axis."""
    center, tilt = Vector(center), tilt or Matrix.Identity(3)
    verts, faces = [], []
    for k in range(n):
        a = k / n * 2 * pi
        out, up = Vector((cos(a), sin(a), 0)), Vector((0, 0, 1))
        mid = Vector((rx * cos(a), ry * sin(a), 0))
        for j in range(8):
            b = j / 8 * 2 * pi
            verts.append(center + tilt @ (mid + out * (thick * bend(cos(b), 3))
                                          + up * ((tall or thick) * bend(sin(b), 3))))
            faces.append((k * 8 + j, k * 8 + (j + 1) % 8, (k + 1) % n * 8 + (j + 1) % 8,
                          (k + 1) % n * 8 + j))
    mesh.add(verts, faces, weights, paint, tone, ink)


def facing(along, up=(0, 0, 1)):
    """A turn that lays local Z along `along`."""
    return Vector(up).rotation_difference(Vector(along).normalized()).to_matrix()


# --- body -------------------------------------------------------------------------------------

def head_rings(face):
    rows = FACES[face] + CROWN
    heights = [mix(rows[0][0], rows[-1][0], 0.5 - 0.5 * cos(pi * i / 27)) for i in range(28)]
    return [[skin_at(a, z, face=face) for a in around(48)] for z in heights]


def head_tone(point):
    """The painted shade under the fringe and beneath the jaw."""
    under = 1 - smooth((point.z - 1.464) / 0.020)
    fringe_ = smooth((point.z - 1.762) / 0.014)
    return 1.0 - 0.15 * max(under, fringe_)


def add_face(name):
    @part("head." + name)
    def head(m):
        m.loft([(ring_, H) for ring_ in head_rings(name)], "skin", ends=(True, True), tone=head_tone)


for _name in FACES:
    add_face(_name)


@part("body.head")
def neck_and_ears(m):
    m.tube([(0, 0.052, 1.38), (0, 0.05, 1.44), (0, 0.048, 1.53)], [0.052, 0.046, 0.05], [only("Spine2"), only("Neck"), both("Neck", "Head", 0.7)], "skin", tone=0.74)
    for s, _ in SIDES:
        c = Vector((s * 0.206, 0.05, 1.6))
        out = Vector((s * 0.8, -0.52, 0)).normalized()
        up = Vector((s * 0.16, 0.1, 1)).normalized()
        side = up.cross(out).normalized()
        back = out.cross(up)
        wide = Vector((s * 0.86, 0.42, 0)).normalized()
        face = wide.cross(up).normalized()
        face = face if face.y < 0 else -face

        def P(a, r, d):
            x = cos(a)
            y = sin(a)
            w = 0.04 * (1 + 0.16 * y)
            return c + wide * (0.026 + w * x * r) + up * (0.056 * y * r) + face * d
        n = 22
        rings = [([P(a, 0.8, -0.02) for a in around(n)], H), ([P(a, 1.0, -0.006) for a in around(n)], H), ([P(a, 1.0, 0.006) for a in around(n)], H), ([P(a, 0.84, 0.01) for a in around(n)], H), ([P(a, 0.66, 0.002) for a in around(n)], H), ([P(a, 0.3, -0.004) for a in around(n)], H)]
        m.loft(rings, "skin", ends=(True, True), tone=[1, 1, 1, 0.98, 0.8, 0.76], ink=[*[INK] * (n * 3), *[0] * (n * 3)])


NOSE = 1.556


def nub(m, size, down=0.0, tone=1.0):
    m.ball(on_face(0, NOSE + down, -0.006), size, H, "skin", ink=0, sides=10, rows=6, tone=tone)


@part("nose.button")
def nose_button(m):
    fill(m, oval2d(0, NOSE, 0.0042, 0.0028, 10), "skin", 0.0040, 0.62)


@part("nose.small")
def nose_small(m):
    stroke(m, [(-0.007, NOSE - 0.004), (0, NOSE - 0.008), (0.007, NOSE - 0.004)], [0.001, 0.0045, 0.001], "skin", 0.0030, 0.55, 6)


@part("nose.pointed")
def nose_pointed(m):
    # A wedge, lit on one side and shaded on the other.
    top, tip = on_face(0, NOSE + 0.034, 0.001), on_face(0, NOSE - 0.004, 0.022)
    left, right, under = on_face(0.013, NOSE - 0.012, 0), on_face(-0.013, NOSE - 0.012, 0), on_face(0, NOSE - 0.014, 0.002)
    m.add([top, tip, right, under], [(0, 1, 2), (2, 1, 3)], H, "skin", 1.0, 0)
    m.add([top, tip, left, under], [(0, 2, 1), (2, 3, 1)], H, "skin", 0.76, 0)
    stroke(m, [(-0.010, NOSE - 0.012), (0, NOSE - 0.016), (0.011, NOSE - 0.011)], [0.001, 0.0042, 0.001], "skin", 0.0030, 0.52, 6)


@part("nose.round")
def nose_round(m):
    nub(m, (0.021, 0.022, 0.017), 0.002)
    m.ball(on_face(-0.004, NOSE + 0.008, 0.0145), (0.006, 0.003, 0.005), H, "glint", ink=0, sides=8, rows=5)
    stroke(m, [(-0.017, NOSE - 0.009), (0, NOSE - 0.0185), (0.017, NOSE - 0.009)], [0.001, 0.0050, 0.001], "skin", 0.0045, 0.58, 8)


@part("nose.broad")
def nose_broad(m):
    nub(m, (0.016, 0.017, 0.013))
    for side, _ in SIDES:
        m.ball(on_face(side * 0.017, NOSE - 0.004, -0.004), (0.010, 0.011, 0.008), H, "skin", ink=0, sides=8, rows=5, tone=0.94)
        fill(m, oval2d(side * 0.010, NOSE - 0.013, 0.0050, 0.0026, 10), "skin", 0.0060, 0.46)


@part("nose.long")
def nose_long(m):
    nub(m, (0.0125, 0.020, 0.013), -0.004)
    stroke(m, [(0.012, NOSE + 0.050), (0.008, NOSE + 0.026), (0.013, NOSE - 0.002)], [0.001, 0.0034, 0.0044], "skin", 0.0035, 0.66, 8)
    stroke(m, [(-0.012, NOSE - 0.013), (0, NOSE - 0.0185), (0.013, NOSE - 0.011)], [0.001, 0.0046, 0.001], "skin", 0.0040, 0.54, 6)


def limb(side):
    name = "Left" if side > 0 else "Right"
    s, e, w = at(name + "Arm"), at(name + "ForeArm"), at(name + "Hand")
    arm, fore = name + "Arm", name + "ForeArm"
    path = [s + Vector((-side * 0.052, 0.004, -0.036)), s + Vector((-side * 0.006, 0, -0.026)),
            s.lerp(e, 0.28), s.lerp(e, 0.6), s.lerp(e, 0.88), e, e.lerp(w, 0.14), e.lerp(w, 0.5),
            e.lerp(w, 0.85), e.lerp(w, 1.05)]
    radii = [0.040, 0.047, 0.048, 0.045, 0.042, 0.041, 0.043, 0.042, 0.034, 0.031]
    weights = [both("Spine2", name + "Shoulder"), both(name + "Shoulder", arm, .5), only(arm), only(arm),
               both(arm, fore, .2), both(arm, fore), both(arm, fore, .8), only(fore), only(fore),
               both(fore, name + "Hand", .4)]
    return name, path, radii, weights


def hand(shape, side, grow=0.0):
    """A palm and fingers, `grow` bigger all round for a glove."""
    name = "Left" if side > 0 else "Right"
    wrist, knuckle = at(name + "Hand"), at(name + "HandMiddle1")
    palm = only(name + "Hand")
    spread = at(name + "HandIndex1") - at(name + "HandPinky1")
    shape.tube([wrist.lerp(knuckle, f) for f in (-0.1, 0.25, 0.6, 0.95, 1.12)],
               [(w + grow, d + grow) for w, d in ((0.030, 0.027), (0.041, 0.029), (0.047, 0.029), (0.045, 0.025), (0.034, 0.016))],
               palm, "skin", across=spread.normalized())
    for finger in ("Index", "Middle", "Ring", "Pinky", "Thumb"):
        joints = [at(f"{name}Hand{finger}{i}") for i in (1, 2, 3, 4)]
        bones = [only(f"{name}Hand{finger}{i}") for i in (1, 2, 3, 3)]
        thick = {"Thumb": 0.0195, "Pinky": 0.0145}.get(finger, 0.0165) + grow
        joints[0] = joints[0].lerp(wrist, 0.15)
        shape.tube(joints, [thick, thick, thick * 0.95, thick * 0.70], bones, "skin", sides=10)
        shape.ball(joints[3], thick * 0.72, bones[3], "skin", sides=10, rows=6)


@part("body.arms")
def arms(m):
    for side, _ in SIDES:
        name, path, radii, weights = limb(side)
        shape = Mesh()
        # It starts inside the shortest sleeve, slim enough never to poke through one.
        begin = path[1].lerp(path[2], 0.55)
        shape.tube([begin, *path[2:]], [0.026, 0.033, 0.040, *radii[4:]], [weights[2], *weights[2:]], "skin")
        hand(shape, side)
        m.fuse(shape, "skin", voxel=0.0052, rounds=3, faces=950)


# --- the drawn face ---------------------------------------------------------------------------

_face = {}


def on_face(x, z, lift=0.0):
    """The place in front of (x, z), `lift` out from the skin of whichever face stands furthest forward."""
    if not _face:
        for name in FACES:
            shape = Mesh()
            shape.loft([(points, H) for points in head_rings(name)], "skin", ends=(True, True))
            _face[name] = BVHTree.FromPolygons(shape.verts, shape.faces)
    hits = [tree.ray_cast(Vector((x, -1, z)), Vector((0, 1, 0))) for tree in _face.values()]
    point, normal, *_ = min((hit for hit in hits if hit[0]), key=lambda hit: hit[0].y)
    if normal.y > 0:
        normal.negate()
    return point + normal * lift


def oval2d(x, z, rx, rz, n=28, soft=2.0):
    return [Vector((x + rx * bend(cos(a), soft), z + rz * bend(sin(a), soft))) for a in around(n)]


def fill(m, outline, paint, lift, tone=1.0, grid=0.021):
    """Paints a closed 2D shape on to the face."""
    outline = [Vector(p) for p in outline]
    n = len(outline)
    low = [min(p[i] for p in outline) for i in (0, 1)]
    high = [max(p[i] for p in outline) for i in (0, 1)]
    inside = []
    x = low[0] + grid / 2
    while x < high[0]:
        z = low[1] + grid / 2
        while z < high[1]:
            spot, hits = Vector((x, z)), False
            for a, b in zip(outline, outline[1:] + outline[:1]):
                if (a.y > z) != (b.y > z) and x < (b.x - a.x) * (z - a.y) / (b.y - a.y) + a.x:
                    hits = not hits
            if hits and min((spot - p).length for p in outline) > grid * 0.35:
                inside.append(spot)
            z += grid
        x += grid
    points, _, faces, *_ = delaunay_2d_cdt(outline + inside, [(i, (i + 1) % n) for i in range(n)],
                                           [], 1, 1e-6)
    tones = [tone(p.x, p.y) if callable(tone) else tone for p in points]
    m.add([on_face(p.x, p.y, lift) for p in points], [tuple(f) for f in faces], H, paint, tones, 0)


def stroke(m, points, widths, paint, lift, tone=1.0, count=14):
    """A brush line on the face: `widths` runs along it from start to end."""
    line = [p.to_2d() for p in curve([(x, z, 0) for x, z in points], count)]
    left, right = [], []
    for i, p in enumerate(line):
        way = (line[min(i + 1, count)] - line[max(i - 1, 0)]).normalized()
        f = i / count * (len(widths) - 1)
        k = min(int(f), len(widths) - 2)
        half = mix(widths[k], widths[k + 1], smooth(f - k)) / 2
        out = Vector((-way.y, way.x)) * max(half, 0.0006)
        left.append(p + out)
        right.append(p - out)
    fill(m, left + right[::-1], paint, lift, tone)


EYE = (0.0985, 1.622)


def spot(side, u, v):
    """A place beside the eye: `u` outward from its middle, `v` up."""
    return side * (EYE[0] + u), EYE[1] + v


def open_eye(m, side, rx=0.0415, up=0.050, down=0.042, tilt=0.0, lid=0.0, iris=1.0, lashes=0, heavy=1.0, star=False):
    """`up` and `down` open the eye, `tilt` raises its outer corner, and `lid` covers it from above.
    `lashes` counts the flicks, and `heavy` thickens the line over it."""
    def place(u, v):
        return spot(side, u, v + tilt * u)
    top = up - lid
    white = [Vector(place(0.001 + rx * bend(cos(a), 2.3), min((up if sin(a) > 0 else down) * bend(sin(a), 2.3), top))) for a in around(40)]
    # The lid throws a shade over the white.
    fill(m, white, "white", 0.0020, lambda x, z: mix(1.0, 0.74, smooth((z - EYE[1] - top + 0.038) / 0.022)), grid=0.009)
    cu, cv, ix, iz = -0.003, -0.001 + (up - 0.050) * 0.4, 0.0335 * iris, 0.0520 * iris * min((up + down) / 0.092, 1.12)
    def disc(scale, n=32):
        return [Vector(place(cu + ix * scale * cos(a), max(min(cv + iz * scale * sin(a), top), -down - 0.020))) for a in around(n)]
    middle = EYE[1] + cv
    # A dark rim, then the colour: deep under the lid and glowing at the bottom.
    fill(m, disc(1.0), "liner", 0.0030, grid=0.012)
    fill(m, disc(0.88), "eyes", 0.0040, lambda x, z: mix(1.0, 0.30, smooth(((z - middle) / iz + 0.80) / 0.92)), grid=0.0065)
    fill(m, [Vector(place(cu + 0.0150 * iris * cos(a), min(cv + 0.004 + 0.0235 * iris * sin(a), top))) for a in around(22)], "liner", 0.0050, 0.62)
    # Both eyes catch the same light.
    x, z = place(cu, cv)
    if star:
        for px, pz, size in ((x - 0.008, z + 0.018, 0.017), (x + 0.011, z - 0.022, 0.008)):
            fill(m, [Vector((px + cos(a) * r, pz + sin(a) * r)) for k, a in enumerate(around(8))
                     for r in (size if k % 2 == 0 else size * 0.34,)], "glint", 0.0060)
    else:
        fill(m, oval2d(x - 0.0105, z + min(0.022, top - 0.018), 0.0082, min(0.0105, top * 0.3), 18), "glint", 0.0060)
        fill(m, oval2d(x + 0.0110, z - iz * 0.48, 0.0036, 0.0044, 12), "glint", 0.0060)
    # The lash line sweeps past the outer corner and curls under.
    high, wide = top / 0.050, rx / 0.0415
    line = [(-0.044, 0.014), (-0.036, 0.036), (-0.012, 0.0535), (0.018, 0.0540), (0.041, 0.037), (0.053, 0.010), (0.054, -0.010)]
    stroke(m, [place(u * wide, v * high if v > 0 else v) for u, v in line], [w * heavy for w in (0.0015, 0.0085, 0.0125, 0.0150, 0.0155, 0.0120, 0.0010)], "liner", 0.0070, count=28)
    for k in range(lashes):
        u, v = (0.050 - k * 0.009) * wide, (0.016 + k * 0.016) * high
        stroke(m, [place(u - 0.006, v - 0.002), place(u + 0.007, v + 0.004), place(u + 0.017, v + 0.015)], [0.010, 0.0075, 0.0010], "liner", 0.0072, count=6)
    # The fold of the lid.
    fold = top + 0.016 + lid * 0.2
    stroke(m, [place(-0.030, fold), place(-0.012, fold + 0.008), place(0.008, fold + 0.009)], [0.0006, 0.0024, 0.0006], "skin", 0.0040, 0.55, 8)


def add_eyes(name, **shape):
    @part("eyes." + name)
    def eyes(m):
        for side, _ in SIDES:
            open_eye(m, side, **shape)


for _name, _shape in {
    "round": {}, "lash": {"lashes": 2}, "doll": {"rx": 0.045, "up": 0.055, "down": 0.045, "iris": 1.10, "lashes": 3},
    "cat": {"tilt": 0.24, "up": 0.043, "down": 0.034, "rx": 0.044, "lashes": 1, "iris": 0.95}, "gentle": {"tilt": -0.17, "up": 0.046, "down": 0.040, "lashes": 1},
    "keen": {"tilt": 0.15, "lid": 0.010, "iris": 0.94, "heavy": 1.1}, "sleepy": {"lid": 0.022, "tilt": -0.06, "heavy": 1.1},
    "narrow": {"tilt": 0.10, "up": 0.033, "down": 0.026, "rx": 0.043, "iris": 0.86}, "wide": {"up": 0.054, "down": 0.047, "iris": 0.82},
    "star": {"up": 0.053, "down": 0.044, "iris": 1.06, "star": True},
}.items():
    add_eyes(_name, **_shape)


@part("eyes.dot")
def eyes_dot(m):
    """The simplest eye: a dark oval with a light in it."""
    for side, _ in SIDES:
        x, z = spot(side, -0.004, -0.004)
        fill(m, oval2d(x, z, 0.0195, 0.0310, 24), "liner", 0.0030)
        fill(m, oval2d(x - 0.0060, z + 0.0130, 0.0062, 0.0080, 12), "glint", 0.0042)


def shut_eye(m, side, arch):
    """`arch` up is a laugh, down is a rest."""
    stroke(m, [spot(side, -0.040, -0.010), spot(side, -0.022, -0.010 + arch * 0.75),
               spot(side, 0, -0.010 + arch), spot(side, 0.024, -0.010 + arch * 0.70),
               spot(side, 0.046, -0.012)], [0.0035, 0.0100, 0.0120, 0.0105, 0.0035], "liner", 0.0050, count=18)
    if arch < 0:
        for u in (0.030, 0.042):
            stroke(m, [spot(side, u - 0.006, -0.018), spot(side, u + 0.008, -0.030)],
                   [0.005, 0.001], "liner", 0.0050, count=4)


@part("eyes.happy")
def eyes_happy(m):
    for side, _ in SIDES:
        shut_eye(m, side, 0.030)


@part("eyes.rest")
def eyes_rest(m):
    for side, _ in SIDES:
        shut_eye(m, side, -0.018)


@part("eyes.wink")
def eyes_wink(m):
    open_eye(m, 1)
    shut_eye(m, -1, 0.026)


def brows(m, inner, middle, outer, thick, start=-0.040, end=0.044, tail_=0.18):
    for side, _ in SIDES:
        points = [spot(side, u, v + 0.010) for u, v in ((start, inner), (mix(start, end, 0.45), middle), (end, outer))]
        stroke(m, points, [thick * 0.45, thick * 0.80, thick * 0.66, thick * tail_], "hair", 0.0058, 0.62, 14)


def add_brows(name, *shape, **more):
    part("brows." + name)(lambda m: brows(m, *shape, **more))


for _name, _shape, _more in (("soft", (0.079, 0.087, 0.074, 0.0100), {}), ("bold", (0.081, 0.089, 0.077, 0.0145), {}), ("stern", (0.060, 0.076, 0.084, 0.0155), {}),
                             ("worried", (0.090, 0.085, 0.066, 0.0110), {}), ("thin", (0.074, 0.091, 0.074, 0.0055), {}), ("bushy", (0.074, 0.084, 0.076, 0.0215), {"tail_": 0.5}),
                             ("flat", (0.077, 0.079, 0.076, 0.0125), {"tail_": 0.45}), ("short", (0.080, 0.088, 0.083, 0.0170), {"start": -0.030, "end": 0.006, "tail_": 0.6})):
    add_brows(_name, *_shape, **_more)


LIP = 1.516


def open_mouth(m, wide, deep, top=0.004, teeth=True):
    """A laughing mouth: a flat-topped bowl with a tongue."""
    shape = [Vector((wide * u, LIP + 0.010 + top * (1 - u * u))) for u in (-1, -0.5, 0, 0.5, 1)]
    shape = [Vector((p.x, LIP + 0.012 - 0.004 * (1 - (p.x / wide) ** 2))) for p in shape]
    shape += [Vector((wide * cos(a), LIP + 0.012 - deep * sin(a) ** 0.8))
              for a in (pi * k / 14 for k in range(1, 14))]
    edge = [Vector((p.x * 1.10, LIP + (p.y - LIP) * 1.0 + (0.0030 if i < 5 else -0.0030)))
            for i, p in enumerate(shape)]
    fill(m, edge, "liner", 0.0028)
    fill(m, shape, "mouth", 0.0040)
    fill(m, oval2d(0, LIP + 0.012 - deep * 0.80, wide * 0.52, deep * 0.24, 16), "tongue", 0.0050)
    if teeth:
        fill(m, [Vector((wide * 0.80 * u, LIP + 0.012 - 0.004 * (1 - u * u))) for u in (-1, -0.5, 0, 0.5, 1)]
             + [Vector((wide * 0.72 * u, LIP + 0.0035 - 0.003 * (1 - u * u))) for u in (1, 0.5, 0, -0.5, -1)],
             "white", 0.0050)


def line_mouth(m, points, thick=0.0062):
    stroke(m, [(x, LIP + z) for x, z in points], [0.0018, thick, thick, 0.0018], "lips", 0.0035, count=14)


@part("mouth.smile")
def mouth_smile(m):
    line_mouth(m, [(-0.026, 0.004), (-0.010, -0.002), (0.010, -0.002), (0.026, 0.004)], 0.0050)


@part("mouth.smirk")
def mouth_smirk(m):
    line_mouth(m, [(-0.022, -0.002), (0.004, -0.003), (0.024, 0.004), (0.036, 0.013)])


@part("mouth.flat")
def mouth_flat(m):
    line_mouth(m, [(-0.020, 0), (0, 0.001), (0.020, 0)])


@part("mouth.frown")
def mouth_frown(m):
    line_mouth(m, [(-0.024, -0.005), (-0.010, 0.004), (0.010, 0.004), (0.024, -0.005)])


@part("mouth.laugh")
def mouth_laugh(m):
    open_mouth(m, 0.034, 0.032)


@part("mouth.oh")
def mouth_oh(m):
    fill(m, oval2d(0, LIP - 0.002, 0.0145, 0.0175, 20), "liner", 0.0028)
    fill(m, oval2d(0, LIP - 0.002, 0.0115, 0.0145, 20), "mouth", 0.0040)


@part("mouth.grin")
def mouth_grin(m):
    """All teeth."""
    top = [Vector((0.036 * u, LIP + 0.009 + 0.004 * u * u)) for u in (-1, -0.5, 0, 0.5, 1)]
    low = [Vector((0.036 * cos(a), LIP + 0.011 - 0.024 * sin(a) ** 0.9)) for a in (pi * k / 10 for k in range(1, 10))]
    center = Vector((0, LIP))
    fill(m, [center + (p - center) * 1.13 for p in top + low], "liner", 0.0028)
    fill(m, top + low, "white", 0.0040)
    stroke(m, [(-0.030, LIP + 0.001), (0, LIP - 0.004), (0.030, LIP + 0.001)], [0.0008, 0.0022, 0.0008], "skin", 0.0052, 0.5, 8)


@part("mouth.cat")
def mouth_cat(m):
    line_mouth(m, [(-0.026, 0.005), (-0.013, -0.006), (0, 0.004)], 0.0052)
    line_mouth(m, [(0, 0.004), (0.013, -0.006), (0.026, 0.005)], 0.0052)


@part("mouth.pout")
def mouth_pout(m):
    fill(m, oval2d(0, LIP + 0.0035, 0.0125, 0.0046, 14), "lips", 0.0035, 0.86)
    fill(m, oval2d(0, LIP - 0.0055, 0.0110, 0.0056, 14), "lips", 0.0035)
    stroke(m, [(-0.015, LIP), (0, LIP - 0.0008), (0.015, LIP)], [0.001, 0.0026, 0.001], "liner", 0.0045, count=6)


def soft_spot(m, x, z, rx, rz, paint, lift, n=8):
    """A blush with no edge: the picture on it fades out to nothing."""
    places = [(i / n, j / n) for j in range(n + 1) for i in range(n + 1)]
    faces = [(k, k + 1, k + n + 2, k + n + 1) for k in range(n * (n + 1)) if k % (n + 1) < n]
    m.add([on_face(x + rx * (2 * u - 1), z + rz * (2 * v - 1), lift) for u, v in places], faces, H, paint, 1.0, 0, uv=places)


@part("cheeks.blush")
def blush(m):
    for side, _ in SIDES:
        soft_spot(m, side * 0.142, 1.556, 0.044, 0.026, "blush", 0.0030)


@part("cheeks.rosy")
def rosy(m):
    """A deeper blush, hatched."""
    for side, _ in SIDES:
        soft_spot(m, side * 0.142, 1.556, 0.052, 0.034, "blush", 0.0034)
        for u in (-0.012, 0, 0.012):
            stroke(m, [(side * 0.142 + u + 0.004, 1.563), (side * 0.142 + u - 0.004, 1.549)], [0.0012, 0.0036, 0.0012], "lips", 0.0044, count=4)


@part("cheeks.freckles")
def freckles(m):
    for side, _ in SIDES:
        for u, v in ((-0.018, 0.004), (0, -0.005), (0.017, 0.005), (-0.008, 0.010)):
            fill(m, oval2d(side * (0.130 + u), 1.560 + v, 0.0040, 0.0036, 10), "skin", 0.0032, 0.60)


@part("cheeks.mole")
def mole(m):
    fill(m, oval2d(0.050, 1.540, 0.0046, 0.0046, 10), "liner", 0.0034)


@part("cheeks.scar")
def scar(m):
    stroke(m, [(-0.166, 1.606), (-0.140, 1.588), (-0.112, 1.574)], [0.0010, 0.0060, 0.0010], "lips", 0.0036, count=8)
    for x, z in ((-0.150, 1.595), (-0.128, 1.582)):
        stroke(m, [(x - 0.005, z - 0.008), (x + 0.005, z + 0.008)], [0.001, 0.0036, 0.001], "lips", 0.0040, count=4)


# --- sewing -----------------------------------------------------------------------------------

class Cloth:
    """The skin just made, so seams, pockets and folds can be laid on it."""

    def __init__(self, mesh, first=0):
        self.mesh, self.faces = mesh, mesh.faces[first:]
        self.tree = BVHTree.FromPolygons(mesh.verts, self.faces)

    def on(self, point, lift=0.002):
        """The nearest place on the cloth to `point`, which is given a little outside; with its way out and weights."""
        point = Vector(point)
        spot, out, face, far = self.tree.find_nearest(point)
        if far > 1e-4 and (point - spot).dot(out) < 0:
            out = -out
        blend = {}
        for i in self.faces[face]:
            near = 1 / ((self.mesh.verts[i] - spot).length + 0.003) ** 2
            for bone, weight in self.mesh.weights[i].items():
                blend[bone] = blend.get(bone, 0) + weight * near
        total = sum(blend.values())
        best = sorted(blend.items(), key=lambda kv: -kv[1])[:4]
        return spot + out * lift, out, {bone: weight / total for bone, weight in best}


def crease(m, cloth, points, wide=0.005, paint="top", tone=0.76, lift=0.0016, count=8, blunt=0.0, ink=0):
    """A painted line on the cloth: a fold, drawn to a point at both ends, or a seam where `blunt` is 1."""
    line = [cloth.on(p, lift) for p in curve(points, count)]
    rings = []
    for i, (p, out, blend) in enumerate(line):
        along = line[min(i + 1, count)][0] - line[max(i - 1, 0)][0]
        side = along.cross(out)
        side = side.normalized() if side.length > 1e-7 else out.orthogonal().normalized()
        w = wide * max(sin(pi * i / count) ** 0.7 if 0 < i < count else 0.0, blunt, 0.04)
        rings.append(([p + side * w, p - side * w] if wide < 0.004 else [p + side * w, p + out * min(w * 0.35, 0.0022), p - side * w], blend))
    # An open strip: nothing under it is ever seen.
    m.loft(rings, paint, closed=False, tone=tone, ink=ink)


def stitches(m, cloth, points, paint="top", tone=1.35, step=0.013, wide=0.0016, lift=0.0022):
    """A row of thread along a line."""
    fine = curve(points, 40)
    far = [0.0]
    for a, b in zip(fine, fine[1:]):
        far.append(far[-1] + (b - a).length)
    number = max(int(far[-1] / step), 1)

    def place(d):
        k = next((i for i in range(40) if far[i + 1] >= d), 39)
        return fine[k].lerp(fine[k + 1], min((d - far[k]) / max(far[k + 1] - far[k], 1e-6), 1))
    for j in range(number):
        d = (j + 0.2) * far[-1] / number
        crease(m, cloth, [place(d), place(d + 0.6 * far[-1] / number)], wide, paint, tone, lift, 1, 1.0)


def patch(m, cloth, hint, paint, tone=1.0, lift=0.006, across=5, up=5, ink=FINE, sunk=0.003):
    """A piece of cloth sewn on: `hint(u, v)`, both from -1 to 1, gives points near where it lies."""
    verts, weights, faces = [], [], []
    for j in range(up + 1):
        for i in range(across + 1):
            p, _, blend = cloth.on(hint(i / across * 2 - 1, j / up * 2 - 1), lift)
            verts.append(p)
            weights.append(blend)
    n = across + 1
    for j in range(up):
        for i in range(across):
            faces.append((j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i))
    rim = [*range(n), *(j * n + across for j in range(1, up)), *range(up * n + across, up * n - 1, -1), *(j * n for j in range(up - 1, 0, -1))]
    base = len(verts)
    for i in rim:
        u, v = (i % n) / across * 2 - 1, (i // n) / up * 2 - 1
        p, _, blend = cloth.on(hint(u, v), -sunk)
        verts.append(p)
        weights.append(blend)
    k = len(rim)
    for i in range(k):
        faces.append((rim[i], base + i, base + (i + 1) % k, rim[(i + 1) % k]))
    m.add(verts, faces, weights, paint, tone, ink)


def pocket(m, cloth, place, paint, tone=0.94, lift=0.007, flap=None, thread=1.3, button="metal", point=0.25):
    """A patch pocket with a pointed foot; `place(x, y)` turns -1..1 into a point near the cloth."""
    def foot(u, v):
        low = max(-v, 0)
        return place(u * (1 - 0.16 * low ** 3), v - point * low * (1 - abs(u)))
    patch(m, cloth, foot, paint, tone, lift)
    first = len(m.faces) - 1
    edge = [foot(u, v) for u, v in ((-0.84, 0.95), (-0.84, 0.1), (-0.80, -0.78), (0, -0.84), (0.80, -0.78), (0.84, 0.1), (0.84, 0.95))]
    if thread:
        stitches(m, cloth, edge, paint, thread, lift=lift + 0.0022)
    if flap:
        patch(m, cloth, lambda u, v: place(u * 1.08, 0.80 + v * 0.34 - 0.20 * (1 - abs(u)) * (v < 0) * -v), paint, tone * flap, lift + 0.006, 5, 2)
        at_ = cloth.on(place(0, 0.46), lift + 0.0085)
        if button:
            m.ball(at_[0], (0.0072, 0.0072, 0.0035), at_[2], button, facing(at_[1]), sides=9, rows=4, ink=0.0018)
    else:
        crease(m, cloth, [place(-0.96, 0.76), place(0, 0.76), place(0.96, 0.76)], 0.0018, paint, tone * 0.72, lift + 0.002, 4, 1.0)


def on_torso(a, z, wide, tall, side=1, rows=None, out=0.06):
    """Places for a patch on the body: `a` and `wide` in degrees."""
    return lambda u, v: oval(rows or TORSO, z + v * tall, radians(side * (a + u * wide)), out)


def on_arm(side, s, turn_=0.0, out=0.10):
    """A point outside the sleeve: `s` counts the joints of `limb`, `turn_` is 0 in front and 90 outward."""
    path = limb(side)[1]
    k = min(int(s), len(path) - 2)
    spot, way = path[k].lerp(path[k + 1], s - k), (path[k + 1] - path[k]).normalized()
    front = Vector((0, -1, 0))
    front = (front - way * front.dot(way)).normalized()
    away = front.cross(way) * side
    if away.x * side < 0:
        away = -away
    return spot + (front * cos(radians(turn_)) + away * sin(radians(turn_))) * out


def on_leg(side, z, turn_=0.0, out=0.12):
    """A point outside the trouser leg; `turn_` is 0 in front, 90 outward and 180 behind."""
    return down_leg(side, z) + Vector((side * sin(radians(turn_)) * out, -cos(radians(turn_)) * out, 0))


def button(m, cloth, point, paint="metal", size=0.0085, lift=0.003):
    """Four holes would never show: a rim and a dimple do."""
    p, out, blend = cloth.on(point, lift)
    face = facing(out)
    m.ball(p, (size, size, size * 0.45), blend, paint, face, sides=11, rows=4, ink=0.0020)
    m.ball(p + out * size * 0.36, (size * 0.45, size * 0.45, size * 0.12), blend, paint, face, sides=8, rows=3, tone=0.66, ink=0)


def over_belt(z):
    """How much further out a top worn over the belt stands, so the belt never shows through."""
    return 0.026 * smooth((1.110 - z) / 0.050)


def crumpled(sleeve=6, waist=0.0035, elbow=0.0045):
    """Folds pressed into a top: slanting at the waist, gathered inside the elbows."""
    arms = []
    for side, _ in SIDES:
        path = limb(side)[1]
        arms.append((path[5], (path[7] - path[2]).normalized()))

    def push(p):
        e = 0.0
        if abs(p.x) < 0.19:
            a = atan2(p.x, 0.035 - p.y)
            e += waist * smooth((1.17 - p.z) / 0.10) * sin(p.z * 150 + 3.2 * abs(a)) * (0.5 + 0.5 * cos(a * 5) ** 2)
        if sleeve >= 6:
            for joint, way in arms:
                t = (p - joint).dot(way)
                if (p - joint - way * t).length < 0.10:
                    e += elbow * 2.718 ** (-(t / 0.060) ** 2) * sin(t * 165 + (p.y - joint.y) * 22)
        return e
    return push


def rumple(m, cloth, paint, sleeve=6, tone=0.80, waist=True, back=True):
    """The painted folds of a top: from under the arms, round the elbows and up from the waist."""
    for side, _ in SIDES:
        t = lambda a, z: oval(TORSO, z, side * radians(a), 0.06)
        crease(m, cloth, [t(54, 1.300), t(44, 1.290), t(32, 1.302)], 0.0050, paint, tone)
        crease(m, cloth, [t(58, 1.255), t(50, 1.238), t(42, 1.238)], 0.0042, paint, tone)
        if back:
            crease(m, cloth, [t(118, 1.290), t(134, 1.262), t(148, 1.262)], 0.0052, paint, tone)
            crease(m, cloth, [t(114, 1.236), t(126, 1.200), t(136, 1.186)], 0.0042, paint, tone)
        if waist:
            for a, low, high, lean in ((24, 1.062, 1.128, 5), (52, 1.058, 1.150, -7), (98, 1.060, 1.135, 6), (140, 1.060, 1.150, -8), (166, 1.062, 1.115, 4)):
                crease(m, cloth, [t(a, low), t(a + lean * 0.3, mix(low, high, 0.5)), t(a + lean, high)], 0.0046, paint, tone)
        if sleeve >= 6:
            for s, a, b, drop in ((4.2, 8, 96, 0.34), (4.9, -34, 58, 0.22), (5.6, 4, 84, -0.26)):
                crease(m, cloth, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0048, paint, tone)
        if sleeve >= 8:
            for s, a, b, drop in ((6.6, 20, 88, 0.18), (7.3, -20, 50, -0.14)):
                crease(m, cloth, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0044, paint, tone)


def slab(m, place, across, up, paint, weights, thick=0.012, tone=1.0, ink=INK):
    """A thick piece of cloth; `place(u, v, grow)` with u and v from 0 to 1."""
    outer = [([place(i / across, j / up, 0) for i in range(across + 1)] + [place(i / across, j / up, -thick) for i in range(across, -1, -1)], weights) for j in range(up + 1)]
    m.loft(outer, paint, ends=(True, True), tone=tone, ink=ink)


def binding(m, line, paint, thick=0.0070, tone=1.0, weights=None, closed=False):
    """A rolled edge along a line of points."""
    line = [*line, line[0]] if closed else line
    m.tube(line, [thick] * len(line), [(weights or torso_weights)(p) for p in line], paint, sides=6, ends=(not closed, not closed), ink=0.0022, tone=tone)


# --- legs and bottoms -------------------------------------------------------------------------

def leg(side):
    name = "Left" if side > 0 else "Right"
    h, k, a = at(name + "UpLeg"), at(name + "Leg"), at(name + "Foot")
    return name, h, k, a


def leg_weights(name, h, k, a):
    """By height: hips, thigh, shin, and a soft knee between."""
    def weigh(point):
        z = point.z
        if z > k.z + 0.06:
            f = smooth((z - h.z + 0.09) / 0.12) * 0.6
            return {name + "UpLeg": 1 - f, "Hips": f}
        if z > k.z - 0.06:
            f = smooth((k.z + 0.06 - z) / 0.12)
            return {name + "UpLeg": 1 - f, name + "Leg": f}
        f = smooth((a.z + 0.05 - z) / 0.09)
        return {name + "Leg": 1 - f, name + "Foot": f}
    return weigh


def down_leg(side, z):
    """The middle of the leg at height `z`."""
    _, h, k, a = leg(side)
    if z >= k.z:
        return h.lerp(k, (h.z - z) / (h.z - k.z))
    return k.lerp(a, (k.z - z) / (k.z - a.z))


def bare_legs(m, top=0.90):
    """The legs from the feet up to `top`, which short trousers keep low so nothing pokes through."""
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        rows = [(0.90, .070), (0.82, .076), (0.70, .070), (0.60, .060), (0.53, .055), (0.46, .056),
                (0.37, .057), (0.27, .050), (0.18, .042), (0.10, .040)]
        rows = [row for row in rows if row[0] <= top]
        m.tube([down_leg(side, z) for z, _ in rows], [r for _, r in rows], [weigh(Vector((0, 0, z))) for z, _ in rows],
               "skin", sides=16, tone=lambda p: 0.80 if p.z > 0.66 else 1.0)


def belt(m, z=WAIST, grow=0.012):
    waist = both("Hips", "Spine", .3)
    first = len(m.faces)
    m.loft([([oval(HIPS, z + dz, a, grow + g) for a in around(30)], waist)
            for dz, g in ((-0.021, 0), (-0.019, 0.008), (0.019, 0.008), (0.021, 0))], "leather", ink=FINE)
    strip = Cloth(m, first)
    for dz in (-0.0135, 0.0135):
        for a in (-150, -90, -30, 30, 90, 150):
            stitches(m, strip, [oval(HIPS, z + dz, radians(a + b), 0.05) for b in (-29, 0, 29)], "leather", 1.45, 0.016, 0.0013)
    # The loops it runs through.
    for a in (-48, 48, 112, -112, 180):
        patch(m, strip, on_torso(a, z, 4.5, 0.029, rows=HIPS), "bottom", 0.90, 0.005, 2, 3, 0.0022)
    # A framed buckle with its prong, and the end of the belt tucked away.
    front = oval(HIPS, z, 0, grow + 0.013)
    frame = [front + Vector((0.027 * bend(cos(a), 5), -0.003, 0.025 * bend(sin(a), 5))) for a in around(20)]
    m.tube([*frame, frame[0]], [0.0052] * 21, waist, "metal", sides=7, ends=(False, False), ink=0.0022)
    m.tube([front + Vector((-0.026, -0.004, 0)), front + Vector((0, -0.009, 0)), front + Vector((0.026, -0.005, 0))], [0.0034] * 3, waist, "metal", sides=6, ink=0.0016, tone=0.9)
    patch(m, strip, on_torso(27, z, 3.0, 0.023, rows=HIPS), "leather", 0.72, 0.005, 2, 2, 0.002)


def leg_folds(p):
    """Folds pressed into trousers: behind and over the knee, and slack above the hem."""
    if p.z > 0.86:
        return 0.0
    side = 1 if p.x > 0 else -1
    a = atan2((p.x - down_leg(side, p.z).x) * side, -(p.y - down_leg(side, p.z).y))
    knee = 2.718 ** (-((p.z - 0.56) / 0.075) ** 2)
    return 0.0050 * knee * sin(p.z * 135 + 2.0 * abs(a)) + 0.0030 * smooth((0.84 - p.z) / 0.2) * sin(p.z * 70 + 2.6 * a)


def hips_and_legs(m, rows, faces, tone=1.0, folds=leg_folds):
    """Trousers in one skin; `rows` are heights down the leg with a radius."""
    shape = Mesh()
    shape.loft([([oval(HIPS, z, a, 0.004) for a in around(28)], only("Hips"))
                for z in (0.845, 0.880, 0.915, 0.950, 0.990, 1.020, 1.046)], "bottom", ends=(True, True))
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        shape.tube([down_leg(side, z) + Vector((side * 0.004, 0, 0)) for z, _ in rows], [r for _, r in rows],
                   [weigh(Vector((0, 0, z))) for z, _ in rows], "bottom", sides=18)
    return m.fuse(shape, "bottom", faces=faces, tone=tone, crumple=folds)


def leg_creases(m, cloth, low=0.46, tone=0.78):
    """The painted folds of trousers: fanned from the crotch, round the knees and stacked at the hem."""
    hip = lambda side, a, z: oval(HIPS, z, side * radians(a), 0.05)
    for side, _ in SIDES:
        crease(m, cloth, [hip(side, 4, 0.880), on_leg(side, 0.868, -20), on_leg(side, 0.872, 22)], 0.0050, "bottom", tone)
        crease(m, cloth, [on_leg(side, 0.838, -66), on_leg(side, 0.812, -28), on_leg(side, 0.806, 6)], 0.0046, "bottom", tone)
        crease(m, cloth, [hip(side, 176, 0.885), on_leg(side, 0.862, 160), on_leg(side, 0.868, 122)], 0.0056, "bottom", tone)
        for z, a, b, drop in ((0.600, -40, 40, 0.012), (0.565, 60, -18, 0.014), (0.535, -30, 46, -0.012), (0.570, 150, 215, 0.010), (0.540, 210, 140, 0.008)):
            if z > low + 0.05:
                crease(m, cloth, [on_leg(side, z, a), on_leg(side, z - drop, (a + b) / 2), on_leg(side, z, b)], 0.0046, "bottom", tone)
        for k, (a, b) in enumerate(((-30, 48), (120, 40), (150, 230))):
            z = low + 0.030 + 0.014 * k
            crease(m, cloth, [on_leg(side, z, a), on_leg(side, z + 0.010, (a + b) / 2), on_leg(side, z + 0.002, b)], 0.0042, "bottom", tone)


def seams(m, cloth, low, thread=1.38, fly=True):
    """What makes cloth into trousers: side seams, a fly, slant pockets and two behind, all topstitched."""
    hip = lambda side, a, z: oval(HIPS, z, side * radians(a), 0.05)
    for side, _ in SIDES:
        side_ = [hip(side, 92, 1.02), hip(side, 92, 0.93), *(on_leg(side, z, 92) for z in (0.84, 0.72, 0.60, 0.50) if z > low + 0.03), on_leg(side, low + 0.02, 92)]
        crease(m, cloth, side_, 0.0019, "bottom", 0.66, 0.0014, 16, 1.0)
        slant = [hip(side, 30, 1.010), hip(side, 44, 0.972), hip(side, 74, 0.940)]
        crease(m, cloth, slant, 0.0030, "bottom", 0.56, 0.0016, 8, 1.0)
        stitches(m, cloth, [hip(side, 27, 1.006), hip(side, 41, 0.964), hip(side, 74, 0.929)], "bottom", thread)
        pocket(m, cloth, on_torso(142, 0.945, 18, 0.036, side, HIPS), "bottom", 0.93, thread=thread)
    if fly:
        crease(m, cloth, [hip(1, 0, 1.008), hip(1, 0, 0.955), hip(1, 0, 0.900)], 0.0019, "bottom", 0.62, 0.0014, 6, 1.0)
        stitches(m, cloth, [hip(1, 9, 1.006), hip(1, 9, 0.955), hip(1, 5, 0.925), hip(1, 0, 0.912)], "bottom", thread)


def turn_up(m, side, z, radius, tall, tone=1.12, paint="bottom", thick=0.012):
    """A cuff folded up over the leg: flared, its raw edge stitched."""
    weigh = leg_weights(*leg(side))
    first = len(m.faces)
    rows = ((-tall, -0.012), (-tall - 0.004, 0.000), (-tall + 0.004, thick * 0.9), (tall * 0.4, thick * 1.1), (tall, thick * 1.5), (tall + 0.003, thick * 0.9), (tall - 0.006, 0.0))
    m.loft([([down_leg(side, z + dz) + Vector((side * 0.004 + (radius + g) * cos(a), (radius + g) * sin(a), 0.003 * sin(3 * a + side))) for a in around(24)], weigh) for dz, g in rows],
           paint, tone=[0.6, 0.9, tone, tone, tone, 0.8, 0.6])
    fold = Cloth(m, first)
    for a in range(0, 360, 90):
        stitches(m, fold, [on_leg(side, z + tall * 0.55, a + b, 0.16) for b in (0, 45, 88)], paint, tone * 1.28, 0.015, 0.0014)
    crease(m, fold, [on_leg(side, z - tall, 92, 0.16), on_leg(side, z + tall, 92, 0.16)], 0.0022, paint, 0.78, 0.0014, 3, 1.0)


def shins(m, rows=((0.46, .055), (0.37, .054), (0.27, .050), (0.18, .042), (0.10, .040)), tone=0.86):
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        m.tube([down_leg(side, z) for z, _ in rows], [r for _, r in rows], [weigh(Vector((0, 0, z))) for z, _ in rows], "skin", tone=tone)


def mend(m, cloth, hint, paint="accent", tone=1.0):
    """A patch over a worn place, sewn down with big stitches."""
    patch(m, cloth, hint, paint, tone, 0.0045, 4, 4, 0.0024)
    e = 0.80
    for a, b in (((-e, -e), (e, -e)), ((e, -e), (e, e)), ((e, e), (-e, e)), ((-e, e), (-e, -e))):
        stitches(m, cloth, [hint(*a), hint((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), hint(*b)], "top", 1.0, 0.015, 0.0020, 0.0068)


@part("bottom.trousers")
def trousers(m):
    # Loose, and gathered a little above the turn-up.
    cloth = hips_and_legs(m, [(0.930, .096), (0.860, .102), (0.760, .099), (0.660, .091), (0.570, .087), (0.520, .091),
                              (0.480, .089), (0.445, .080)], 2700)
    leg_creases(m, cloth, 0.46)
    seams(m, cloth, 0.46)
    for side, _ in SIDES:
        turn_up(m, side, 0.440, 0.081, 0.026)
    mend(m, cloth, lambda u, v: on_leg(1, 0.585 + v * 0.036, 6 + u * 26), "trim")
    shins(m)
    belt(m)


@part("bottom.shorts")
def shorts(m):
    cloth = hips_and_legs(m, [(0.930, .096), (0.860, .102), (0.760, .106), (0.670, .110), (0.625, .110)], 2000)
    leg_creases(m, cloth, 0.62)
    seams(m, cloth, 0.62)
    bare_legs(m, 0.71)
    for side, _ in SIDES:
        turn_up(m, side, 0.628, 0.106, 0.019)
        pocket(m, cloth, lambda u, v: on_leg(side, 0.745 + v * 0.042, 90 + u * 27, 0.16), "bottom", 0.95, 0.010, 0.94)
    belt(m)


def pleat(z, a, grow=0.0, folds=9):
    """A point of a flared skirt, its folds deepening toward the hem and turned a little to one side."""
    deep = smooth((1.02 - z) / 0.34)
    wave = sin(a * folds + 0.55 * sin(a * folds)) + 0.18 * sin(a * folds * 2 + 1)
    return oval(SKIRT, z, a, grow + 0.021 * deep * wave, soft=2.0)


def pleat_tone(folds, top=0.97):
    """Dark in the hollows of the pleats, light along their crests."""
    def tone(p):
        a = atan2(p.x, 0.03 - p.y)
        wave = sin(a * folds + 0.55 * sin(a * folds))
        return mix(1.0, mix(0.70, 1.05, smooth((wave + 0.85) / 1.1)), smooth((top + 0.03 - p.z) / 0.16))
    return tone


def waistband(m, paint, z=1.036, tall=0.022, grow=0.006, tone=0.90, fasten=True):
    waist = both("Hips", "Spine", .3)
    first = len(m.faces)
    m.loft([([oval(SKIRT, z + dz, a, grow + g) for a in around(32)], waist) for dz, g in ((-tall, 0), (-tall + 0.002, 0.008), (tall - 0.002, 0.008), (tall, 0))], paint, tone=tone, ink=FINE)
    band_ = Cloth(m, first)
    for dz in (-tall * 0.62, tall * 0.62):
        for a in range(-180, 180, 60):
            stitches(m, band_, [oval(SKIRT, z + dz, radians(a + b), 0.06) for b in (0, 30, 59)], paint, tone * 1.3, 0.016, 0.0014)
    if fasten:
        for a in (-13, 13):
            button(m, band_, oval(SKIRT, z, radians(a), 0.06), "metal", 0.0095)


def ruffle(m, paint, low, grow, folds=9, tall=0.034, frills=4, weigh=None, place=None):
    """A frill sewn under a hem."""
    place = place or (lambda z, a, g: pleat(z, a, g, folds))
    n = folds * frills * 3
    angles = around(n)
    def frill(z, a, f, side):
        return place(z, a, grow + side + 0.009 * f * cos(a * folds * frills))
    out = [([frill(low + tall * (1 - f), a, f, 0) - Vector((0, 0, 0.004 * f * cos(a * folds * frills * 2))) for a in angles], weigh or hang) for f in (0, 0.5, 1)]
    back = [([frill(low + tall * (1 - f), a, f, -0.006) - Vector((0, 0, 0.004 * f * cos(a * folds * frills * 2))) for a in angles], weigh or hang) for f in (1, 0)]
    shade = lambda p: 1.0
    m.loft([*out, *back], paint, tone=[0.80, 0.94, 1.04, 0.7, 0.6], ink=FINE)


def skirt_cloth(m, paint, hem, low=0.660, folds=9, frill=None):
    heights = [1.046, 1.02, 0.985, 0.95, 0.91, 0.86, 0.81, 0.76, 0.71, low]
    angles = around(folds * 7)
    first = len(m.faces)
    m.loft([([pleat(z, a, 0, folds) for a in angles], hang) for z in heights], paint, tone=pleat_tone(folds))
    cloth = Cloth(m, first)
    for z, tall in ((low + 0.010, 0.014), (low + 0.046, 0.005)):
        m.loft([([pleat(z + dz, a, g, folds) for a in angles], hang)
                for dz, g in ((tall, 0.000), (tall - 0.001, 0.005), (-tall, 0.005), (-tall - 0.001, -0.004))], hem, tone=pleat_tone(folds, 2.0), ink=0.0022)
    # The dark underside.
    m.loft([([pleat(z, a, -0.010, folds) for a in angles], hang) for z in (low, 0.80, 0.93)], paint, tone=0.45, ink=0)
    if frill:
        ruffle(m, frill, low - 0.030, -0.010, folds)
    return cloth


@part("bottom.skirt")
def skirt(m):
    skirt_cloth(m, "bottom", "trim")
    waistband(m, "bottom")
    bare_legs(m)


@part("bottom.jeans")
def jeans(m):
    """Straight to the ankle, over any shoe."""
    cloth = hips_and_legs(m, [(0.930, .094), (0.860, .097), (0.760, .092), (0.660, .085), (0.560, .080), (0.480, .083), (0.400, .090), (0.320, .108), (0.220, .108), (0.140, .110)], 2900)
    leg_creases(m, cloth, 0.17)
    seams(m, cloth, 0.17, 1.6)
    for side, _ in SIDES:
        turn_up(m, side, 0.142, 0.106, 0.020, 1.3)
        # Worn pale over the thigh.
        for a, z0, z1 in ((-8, 0.80, 0.66), (10, 0.77, 0.69)):
            crease(m, cloth, [on_leg(side, z0, a), on_leg(side, (z0 + z1) / 2, a + 3), on_leg(side, z1, a)], 0.010, "bottom", 1.14, 0.0012)
    belt(m)


def braces(m, paint, front=1.300, low=1.045):
    """Straps from a bib over the shoulders to the back of the waist, crossed behind."""
    for side, _ in SIDES:
        line = curve([oval(TORSO, front, side * radians(30), 0.038), oval(TORSO, 1.375, side * radians(36), 0.036),
                      Vector((side * 0.088, 0.046, 1.478)), oval(TORSO, 1.385, pi - side * radians(38), 0.038),
                      oval(TORSO, 1.29, pi - side * radians(22), 0.036), oval(TORSO, 1.19, pi - side * radians(2), 0.038 + 0.004 * side),
                      oval(TORSO, low, pi + side * radians(17), 0.030)], 24)
        first = len(m.faces)
        m.tube(line, [(0.018, 0.006)] * 25, [torso_weights(p) for p in line], paint, sides=8, tone=0.94, ink=FINE)
        clip = oval(TORSO, front - 0.008, side * radians(30), 0.046)
        frame = [clip + Vector((0.020 * bend(cos(a), 4), 0, 0.016 * bend(sin(a), 4))) for a in around(14)]
        m.tube([*frame, frame[0]], [0.0040] * 15, torso_weights, "metal", sides=6, ends=(False, False), ink=0.0018)
        m.ball(clip + Vector((0, -0.002, -0.020)), (0.0105, 0.005, 0.0105), torso_weights, "metal", sides=10, rows=5, ink=0.0018)


@part("bottom.overalls")
def overalls(m):
    """Dungarees: a bib and braces over loose turned-up legs."""
    cloth = hips_and_legs(m, [(0.930, .098), (0.860, .104), (0.760, .101), (0.660, .095), (0.560, .092), (0.470, .094), (0.390, .096), (0.330, .092)], 2800)
    leg_creases(m, cloth, 0.35)
    seams(m, cloth, 0.35, 1.5, False)
    for side, _ in SIDES:
        turn_up(m, side, 0.328, 0.092, 0.026)
    mend(m, cloth, lambda u, v: on_leg(-1, 0.590 + v * 0.040, 4 + u * 26), "accent")
    shins(m, ((0.36, .054), (0.27, .050), (0.18, .042), (0.10, .040)))
    # The waist all the way round, then the bib, which narrows upward.
    m.loft([([oval(TORSO, z, a, g) for a in around(32)], torso_weights) for z, g in ((0.998, 0.014), (1.000, 0.030), (1.050, 0.030), (1.052, 0.014))], "bottom", tone=0.92, ink=FINE)
    first = len(m.faces)
    slab(m, lambda u, v, g: oval(TORSO, mix(1.022, 1.318, v) - 0.010 * v * cos((u - 0.5) * pi), radians(mix(-1, 1, u) * mix(60, 41, smooth(v / 0.45))), 0.031 + g), 14, 10, "bottom", torso_weights, 0.010)
    bib = Cloth(m, first)
    t = on_torso(0, 1.170, 42, 0.148)
    stitches(m, bib, [t(-0.92, -0.75), t(-0.90, 0.2), t(-0.90, 0.90)], "bottom", 1.5)
    stitches(m, bib, [t(0.92, -0.75), t(0.90, 0.2), t(0.90, 0.90)], "bottom", 1.5)
    stitches(m, bib, [t(-0.88, 0.89), t(0, 0.83), t(0.88, 0.89)], "bottom", 1.5)
    pocket(m, bib, on_torso(0, 1.200, 23, 0.052), "bottom", 0.92, 0.007, 0.94, 1.5)
    for side, _ in SIDES:
        for z in (1.014, 1.038):
            m.ball(oval(TORSO, z, side * radians(74), 0.032), (0.005, 0.0085, 0.0085), torso_weights, "metal", sides=9, rows=5, ink=0.0018)
    braces(m, "bottom")


@part("bottom.leggings")
def leggings(m):
    """Close-fitting, for under a long top or a dress."""
    cloth = hips_and_legs(m, [(0.930, .080), (0.860, .084), (0.760, .079), (0.660, .070), (0.560, .064), (0.460, .063), (0.370, .064), (0.270, .057), (0.180, .049), (0.125, .047)], 1900, folds=None)
    for side, _ in SIDES:
        for z, a, b in ((0.575, -40, 40), (0.545, 40, -30), (0.190, -50, 30), (0.165, 40, -30), (0.555, 140, 220)):
            crease(m, cloth, [on_leg(side, z, a), on_leg(side, z - 0.010, (a + b) / 2), on_leg(side, z, b)], 0.0036, "bottom", 0.78)
        crease(m, cloth, [oval(HIPS, 1.02, side * radians(92), 0.05), *(on_leg(side, z, 92) for z in (0.84, 0.60, 0.36, 0.15))], 0.0048, "trim", 1.0, 0.0016, 18, 1.0)


@part("bottom.longskirt")
def longskirt(m):
    """Gathered at the waist, in three tiers to the shin."""
    folds, angles = 8, around(160)
    def cloth(z, a, grow=0.0):
        return pleat(max(z, 0.66), a, grow + 0.10 * max(0.66 - z, 0), folds) + Vector((0, 0, min(z - 0.66, 0)))
    def sway(p):
        # Below the knee the cloth swings with both shins.
        low = smooth((0.62 - p.z) / 0.20) * 0.7
        share = {k: v * (1 - low) for k, v in hang(p).items()}
        left = smooth(p.x / 0.24 + 0.5)
        for bone, part_ in (("LeftLeg", left), ("RightLeg", 1 - left)):
            if low * part_ > 0:
                share[bone] = share.get(bone, 0) + low * part_
        return dict(sorted(share.items(), key=lambda kv: -kv[1])[:4])
    m.loft([([cloth(z, a) for a in angles], sway) for z in (1.046, 1.0, 0.94, 0.88, 0.82, 0.76)], "bottom", tone=pleat_tone(folds))
    # Each tier is fuller than the one above, and gathered where it is sewn on.
    for top, low, grow, n in ((0.785, 0.560, 0.008, 24), (0.590, 0.390, 0.020, 32)):
        rows = []
        for f in (0.0, 0.06, 0.18, 0.45, 0.75, 1.0):
            z = mix(top, low, f)
            rows.append(([cloth(z, a, grow * smooth(f * 6) + 0.0045 * smooth(f * 8) * (1 - 0.6 * f) * cos(a * n)) for a in around(160)], sway))
        m.loft(rows, "bottom", tone=lambda p, t=top, n=n: pleat_tone(folds, 2.0)(p) * (0.80 + 0.20 * smooth((t - p.z) / 0.05)) * (1 + 0.07 * cos(atan2(p.x, 0.03 - p.y) * n) * smooth((p.z - t + 0.10) / 0.08)))
    for z, tall in ((0.402, 0.012), (0.436, 0.004)):
        m.loft([([cloth(z + dz, a, 0.024 + g) for a in angles], sway) for dz, g in ((tall, 0.000), (tall - 0.001, 0.006), (-tall, 0.006), (-tall - 0.001, -0.004))], "trim", tone=pleat_tone(folds, 2.0), ink=0.0022)
    m.loft([([cloth(z, a, -0.016) for a in angles], sway) for z in (0.39, 0.45, 0.52, 0.59, 0.66, 0.73, 0.80, 0.87)], "bottom", tone=0.45, ink=0)
    bare_legs(m, 0.62)
    belt(m)


# --- tops -------------------------------------------------------------------------------------

def bodice(m, paint, upto, sleeve, grow=0.008, low=0.975, faces=2300, top=1.446, puff=0.0, flare=0.010, folds=True, over=False):
    """A top in one skin: the torso and both sleeves, `upto` joints down the arm; `puff` slackens it over a belt."""
    shape = Mesh()
    heights = [low + (top - low) * i / 18 for i in range(19)]
    loose = lambda z: grow + puff * (smooth((z - low) / 0.030) * smooth((low + 0.15 - z) / 0.11) - 0.4 * smooth((low + 0.02 - z) / 0.02)) + (over_belt(z) if over else 0)
    shape.loft([([oval(TORSO, z, a, loose(z)) for a in around(30)], torso_weights) for z in heights],
               paint, ends=(True, True))
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        wider = [flare * smooth(i / max(upto - 1, 1)) for i in range(upto)]
        shape.tube(path[:upto], [r + sleeve + f for r, f in zip(radii, wider)], weights[:upto], paint, sides=18)
    return m.fuse(shape, paint, rounds=9, faces=faces, ease=9, crumple=crumpled(upto) if folds else None,
                  tone=lambda p: 1.0 - 0.20 * smooth((p.z - 1.418) / 0.014) * (abs(p.x) < 0.09))


def cuff(m, side, upto, sleeve, tall, paint, thick=0.010, tone=1.0):
    _, path, radii, weights = limb(side)
    last = upto - 1
    way = path[last] - path[last - 1]
    ring(m, path[last], *(radii[last] + sleeve + 0.008,) * 2, thick, weights[last], paint, facing(way), tone=tone, ink=INK,
         tall=tall)


def ribs(m, side, upto, sleeve, tall, paint, thick=0.010, tone=1.0, number=16):
    """A knitted cuff, fluted along the arm."""
    _, path, radii, weights = limb(side)
    last = upto - 1
    turned_ = facing(path[last] - path[last - 1])
    r = radii[last] + sleeve + 0.006
    rows = ((-tall, -0.008), (-tall, thick * 0.6), (-tall * 0.4, thick), (tall * 0.4, thick), (tall, thick * 0.6), (tall, -0.010))
    m.loft([([path[last] + turned_ @ Vector(((r + g + 0.0022 * cos(k * pi)) * cos(a), (r + g + 0.0022 * cos(k * pi)) * sin(a), z)) for k, a in enumerate(around(number * 2))], weights[last]) for z, g in rows],
           paint, tone=[0.6, *[lambda p: tone] * 4, 0.6], ink=FINE)


def ribbed_hem(m, paint, low, tall, grow, tone=1.0, number=44):
    first = len(m.faces)
    rows = ((0, -0.012), (0.002, 0.0), (tall * 0.5, 0.004), (tall, 0.0), (tall + 0.002, -0.012))
    m.loft([([oval(TORSO, low + dz, a, grow + g + 0.0020 * cos(k * pi)) for k, a in enumerate(around(number * 2))], torso_weights) for dz, g in rows], paint, tone=tone, ink=FINE)


def neckline(m, paint, thick=0.011, grow=0.004):
    ring(m, (0, 0.047, 1.440), 0.066 + grow, 0.062 + grow, thick, only("Spine2"), paint, n=26)
    ring(m, (0, 0.045, 1.428), 0.076 + grow, 0.071 + grow, 0.0022, only("Spine2"), paint, n=26, tone=0.7, ink=0)


def placket(m, cloth, paint="top", low=1.040, high=1.412, heights=(1.375, 1.310, 1.245, 1.180, 1.115, 1.060), wide=5.6, fasten="metal", thread=1.0):
    """The doubled strip down the front of a shirt, with its buttons."""
    patch(m, cloth, lambda u, v: oval(TORSO, mix(low, high, (v + 1) / 2), radians(u * wide), 0.05), paint, 1.03, 0.0042, 2, 14, 0.0022)
    for g in (-1, 1):
        stitches(m, cloth, [oval(TORSO, z, radians(g * wide * 0.66), 0.05) for z in (low + 0.01, (low + high) / 2, high - 0.01)], paint, 0.80, 0.013, 0.0013, 0.0058)
    for z in heights:
        button(m, cloth, oval(TORSO, z, 0, 0.05), fasten, 0.0078, 0.0055)


def collar(m, paint, tone=1.0, size=1.0, out=0.0, thread=0.82):
    """Two pointed leaves turned down from a band round the neck."""
    chest = only("Spine2")
    first = len(m.faces)
    for side, _ in SIDES:
        root = [Vector((0, 0.118, 1.470)), Vector((side * 0.050, 0.104, 1.470)), Vector((side * 0.080, 0.046, 1.468)),
                Vector((side * 0.056, -0.014, 1.456)), Vector((side * 0.008, -0.036, 1.428))]
        tip = [Vector((0, 0.140, 1.432)), Vector((side * 0.066, 0.128, 1.430)), Vector((side * 0.112, 0.044, 1.424)),
               Vector((side * 0.098, -0.046, 1.404)), Vector((side * (0.058 + 0.01 * size), -0.086, 1.366 - 0.022 * size))]
        wider = Vector((side * out, -out, 0))
        inner, outer = curve([p + wider for p in root], 12), curve([p + wider for p in tip], 12)
        rings = []
        for a, b in zip(inner, outer):
            away = Vector((a.x, a.y - 0.046, 0)).normalized()
            up = away * 0.006 + Vector((0, 0, 0.008))
            # It rolls over before it falls.
            rings.append(([a, a + up * 1.3, a.lerp(b, 0.30) + up * 1.5 + Vector((0, 0, 0.004)), b + up * 0.8, b], chest))
        m.loft(rings, paint, ends=(True, True), tone=tone, ink=FINE)
    if thread:
        leaf = Cloth(m, first)
        for side, _ in SIDES:
            wider = Vector((side * out, -out, 0))
            row = [Vector((side * 0.104, 0.030, 1.450)), Vector((side * 0.094, -0.044, 1.424)), Vector((side * 0.056, -0.094, 1.384 - 0.016 * size))]
            stitches(m, leaf, [p + wider + Vector((side * 0.01, -0.02, 0.01)) for p in row], paint, tone * thread, 0.013, 0.0014)


def armhole_seam(m, cloth, paint, tone=0.72, wide=0.0018):
    """Where the sleeve is set in."""
    for side, _ in SIDES:
        for a, b in ((-70, 80), (100, 250)):
            crease(m, cloth, [on_arm(side, 1.12 + 0.30 * abs(sin(radians(t_))) * (0 if cos(radians(t_ - 90)) > 0 else 1), t_, 0.09) for t_ in (a, (a + b) / 2, b)], wide, paint, tone, 0.0014, 10, 1.0)


@part("top.tee")
def tee(m, apple=True):
    cloth = bodice(m, "top", 4, 0.016, grow=0.014, low=1.012, puff=0.012, flare=0.018)
    rumple(m, cloth, "top", 4)
    armhole_seam(m, cloth, "top")
    for side, _ in SIDES:
        cuff(m, side, 4, 0.026, 0.012, "trim", 0.008)
    neckline(m, "trim")
    if not apple:
        return cloth
    # An apple printed on the chest.
    c = on_torso(0, 1.262, 30, 0.056)
    for g in (-1, 1):
        patch(m, cloth, lambda u, v: c(0.17 * g + 0.40 * (u + 0) * (1 - 0.35 * max(-v, 0)) * (1 - 0.12 * v * v), 0.62 * v * (1 - 0.30 * u * u) - 0.10), "trim", 1.0, 0.0022 + 0.0004 * g, 6, 6, 0)
    crease(m, cloth, [c(0, 0.40), c(0.02, 0.66), c(0.10, 0.90)], 0.0034, "trim", 0.62, 0.0030, 5, 0.6)
    crease(m, cloth, [c(0.06, 0.66), c(0.26, 0.86), c(0.50, 0.80)], 0.0120, "accent", 1.0, 0.0030, 7)
    crease(m, cloth, [c(-0.34, 0.24), c(-0.42, 0.02), c(-0.36, -0.20)], 0.0050, "white", 1.0, 0.0034, 6)


@part("top.shirt")
def shirt(m):
    # Sleeves pushed up past the elbow and rolled, tucked in and slack over the belt.
    cloth = bodice(m, "top", 6, 0.020, low=1.012, puff=0.016)
    rumple(m, cloth, "top", 6)
    armhole_seam(m, cloth, "top")
    for side, _ in SIDES:
        cuff(m, side, 6, 0.020, 0.014, "top", 0.015, 0.92)
        _, path, radii, weights = limb(side)
        # The roll shows as a second turn above the first.
        ring(m, path[4].lerp(path[5], 0.42), radii[5] + 0.031, radii[5] + 0.031, 0.011, weights[4], "top", facing(path[5] - path[4]), n=20, tone=0.98, ink=FINE, tall=0.013)
        pocket(m, cloth, on_torso(38, 1.262, 13, 0.034, side), "top", 1.0, 0.0055, 0.96 if side > 0 else None, 0.80)
    placket(m, cloth)
    collar(m, "top", 0.97)


@part("top.blouse")
def blouse(m):
    """A shirt with short sleeves, slim enough to go under a coat."""
    cloth = bodice(m, "top", 4, 0.008, low=1.012, puff=0.010, flare=0.001)
    rumple(m, cloth, "top", 4)
    # Gathers either side of the buttons.
    for side, _ in SIDES:
        for a in (11, 16, 21):
            crease(m, cloth, [oval(TORSO, z, side * radians(a), 0.05) for z in (1.395, 1.330, 1.265)], 0.0024, "top", 0.80, 0.0016, 6, 0.4)
    placket(m, cloth)
    collar(m, "top", 0.97)


@part("top.dress")
def dress(m):
    cloth = bodice(m, "top", 3, 0.026, grow=0.010, low=1.010, flare=0.006)
    rumple(m, cloth, "top", 3)
    skirt_cloth(m, "top", "trim", frill="white")
    bare_legs(m)
    for side, _ in SIDES:
        # Puffed sleeves, gathered into a band.
        for a in (10, 60, 110, 160):
            crease(m, cloth, [on_arm(side, 1.95, a), on_arm(side, 1.60, a + 3), on_arm(side, 1.25, a)], 0.0036, "top", 0.80)
        cuff(m, side, 3, 0.020, 0.010, "trim", 0.009)
        for a in (9, 14):
            crease(m, cloth, [oval(TORSO, z, side * radians(a), 0.05) for z in (1.395, 1.250, 1.075)], 0.0020, "top", 0.80, 0.0016, 8, 1.0)
    placket(m, cloth, "top", 1.062, 1.405, (1.350, 1.285, 1.220, 1.155), 5.0, "trim")
    waistband(m, "trim", 1.040, 0.017, 0.012, 1.0, False)
    collar(m, "trim", 1.0, 0.4)


def clear_of_arm(p, room):
    """Moves a point of a waistcoat out over the sleeve top, so an arm never cuts through it."""
    for side, _ in SIDES:
        path = limb(side)[1]
        for a, b in zip(path[:2], path[1:3]):
            way = b - a
            t = min(max((p - a).dot(way) / way.length_squared, 0), 1)
            off = p - (a + way * t)
            if off.length < room:
                p = p + off.normalized() * min(room - off.length, 0.030)
    return p


def open_shell(m, paint, low, high, grow, gap, steps=9, thick=0.012):
    """A jacket body, open at the front by `gap` radians either side, with its own thickness."""
    first = len(m.faces)
    angles = around(40, gap, 2 * pi - gap)
    heights = [mix(low, high, i / steps) for i in range(steps + 1)]
    fold = lambda z, a: 0.0035 * smooth((1.16 - z) / 0.1) * sin(z * 130 + 3 * abs(turn(a)))
    outer = [([oval(TORSO, z, a, grow + fold(z, a) + over_belt(z)) for a in angles], torso_weights) for z in heights]
    inner = [([oval(TORSO, z, a, grow - thick + over_belt(z)) for a in angles], torso_weights) for z in reversed(heights)]
    m.loft([*outer, *inner, outer[0]], paint, closed=False)
    return Cloth(m, first)


def edging(m, low, high, grow, gap, paint, thick=0.0075):
    """Binding down both front edges and round the hem and neck."""
    for edge in (gap, 2 * pi - gap):
        binding(m, [oval(TORSO, mix(low, high, i / 11), edge, grow + over_belt(mix(low, high, i / 11))) for i in range(12)], paint, thick)
    for z in (low, high):
        binding(m, [oval(TORSO, z, a, grow + over_belt(z)) for a in around(26, gap, 2 * pi - gap)], paint, thick)


@part("top.vest")
def vest(m):
    """A waistcoat: a deep neck, points at the front, bound armholes and a strap to pull it in behind."""
    grow, mid, half = 0.029, 1.322, 0.100
    hole = lambda z: radians(37) * max(1 - ((z - mid) / half) ** 2, 0) ** 0.5
    neck = lambda z: radians(mix(4.5, 37, smooth((z - 1.215) / 0.20)))
    top = 1.421

    def low(a):
        d = degrees(turn(a))
        return 1.048 - 0.036 * max(1 - abs(d - 15) / 15, 0) + 0.010 * smooth((d - 50) / 40)

    def at_(a, z, g):
        return clear_of_arm(oval(TORSO, z, a, grow), 0.082) + (oval(TORSO, z, a, grow + g + over_belt(z)) - oval(TORSO, z, a, grow))
    levels = [0, 0.05, 0.12, 0.2, 0.28, 0.36, 0.44, 0.50, 0.55, 0.60, 0.66, 0.72, 0.78, 0.84, 0.90, 0.95, 0.98, 1.0]
    first = len(m.faces)
    for side, _ in SIDES:
        def front(u, v, g):
            v = levels[round(v * 17)]
            z = mix(1.05, top, v)
            a = mix(neck(z), pi / 2 - hole(z), u)
            z = mix(low(a), top, v)
            return at_(side * a, z, g)
        slab(m, front, 9, 17, "accent", torso_weights, 0.010)

    def behind(u, v, g):
        v = levels[round(v * 17)]
        z = mix(1.05, top, v)
        a = mix(pi / 2 + 1.3 * hole(z), 3 * pi / 2 - 1.3 * hole(z), u)
        return at_(a, mix(low(a), top, v), g)
    slab(m, behind, 20, 17, "accent", torso_weights, 0.010, tone=0.93)
    cloth = Cloth(m, first)
    for side, _ in SIDES:
        edge = [at_(side * neck(z), z, 0) for z in (mix(low(neck(1.05)), top, i / 14) for i in range(15))]
        binding(m, edge, "trim", 0.0068)
        binding(m, [at_(side * (pi / 2 + hole(z) * s), z, 0.001) for s, z in [(-1, mid - half * cos(t)) for t in around(12, 0, pi)] + [(1.3, mid + half * cos(t)) for t in around(12, 0, pi)][:-1]], "trim", 0.0068, closed=True)
        # Darts, welt pockets with their thread, and folds pulling at the buttons.
        t = lambda a, z: oval(TORSO, z, side * radians(a), 0.07)
        crease(m, cloth, [t(40, 1.245), t(41, 1.170), t(38, 1.085)], 0.0020, "accent", 0.62, 0.0014, 8, 0.8)
        patch(m, cloth, lambda u, v: oval(TORSO, 1.128 + v * 0.0105 + u * 0.005, side * radians(56 + u * 17), 0.07), "trim", 1.0, 0.0045, 4, 1, 0.0022)
        crease(m, cloth, [t(8, 1.170), t(18, 1.165), t(28, 1.175)], 0.0040, "accent", 0.76)
        crease(m, cloth, [t(10, 1.105), t(20, 1.108), t(30, 1.122)], 0.0036, "accent", 0.76)
        crease(m, cloth, [t(160, 1.250), t(150, 1.180), t(158, 1.110)], 0.0050, "accent", 0.78)
        # The strap behind, drawn through a buckle.
        patch(m, cloth, lambda u, v: oval(TORSO, 1.118 + v * 0.011, side * radians(137 + u * 38), 0.07), "trim", 0.96, 0.005, 6, 1, 0.0022)
    binding(m, [at_(a, low(a), 0) for a in around(60, neck(1.0), 2 * pi - neck(1.0))], "trim", 0.0068)
    binding(m, [at_(a, top, 0) for a in around(16, neck(top), 2 * pi - neck(top))], "trim", 0.0068)
    crease(m, cloth, [oval(TORSO, z, pi, 0.07) for z in (1.40, 1.25, 1.06)], 0.0018, "accent", 0.66, 0.0014, 10, 1.0)
    ring_ = [oval(TORSO, 1.118 + 0.017 * bend(sin(a), 4), pi + radians(9) * bend(cos(a), 4), 0.038) for a in around(16)]
    m.tube([*ring_, ring_[0]], [0.0038] * 17, torso_weights, "metal", sides=6, ends=(False, False), ink=0.0018)
    # It buttons left over right.
    for z in (1.205, 1.148, 1.092):
        button(m, cloth, oval(TORSO, z, radians(8.5), 0.07), "metal", 0.0098)


@part("top.coat")
def coat(m):
    """A frock coat: broad piped lapels, two rows of buttons, skirts that flare from the waist."""
    gap = radians(22)
    cloth = open_shell(m, "accent", 1.010, 1.418, 0.035, gap)
    angles = around(56, gap, 2 * pi - gap)
    heights = (1.040, 1.000, 0.960, 0.915, 0.865, 0.810, 0.770)
    def tail(z, a, g):
        return pleat(z, a, 0.052 + 0.11 * max(1.03 - z, 0) + g, 6)
    outer = [([tail(z, a, 0) for a in angles], hang) for z in heights]
    inner = [([tail(z, a, -0.012) for a in angles], hang) for z in reversed(heights)]
    first = len(m.faces)
    m.loft([*outer, *inner, outer[0]], "accent", closed=False, tone=[pleat_tone(6)] * 7 + [0.6] * 7 + [pleat_tone(6)])
    skirts = Cloth(m, first)
    binding(m, [tail(0.772, a, 0.001) for a in angles], "trim", 0.0080, weights=hang)
    binding(m, [tail(0.800, a, 0.001) for a in angles], "trim", 0.0030, weights=hang)
    # A half belt over the join, buttoned behind.
    m.loft([([oval(TORSO, 1.036 + dz, a, 0.056 + g) for a in angles], torso_weights) for dz, g in ((-0.019, 0.0), (-0.017, 0.010), (0.017, 0.010), (0.019, 0.0))], "accent", closed=False, tone=0.86, ink=FINE)
    shape = Mesh()
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        shape.tube(path[:8], [r + g for r, g in zip(radii, (0.024, 0.030, 0.029, 0.026, 0.025, 0.027, 0.029, 0.031))],
                   weights[:8], "accent", sides=18)
    sleeves = m.fuse(shape, "accent", faces=1700, ease=6, crumple=crumpled(8, 0))
    for side, _ in SIDES:
        t = lambda a, z: oval(TORSO, z, side * radians(a), 0.07)
        for s, a, b, drop in ((4.2, 8, 96, 0.34), (4.9, -34, 58, 0.22), (5.6, 4, 84, -0.26), (6.5, 20, 88, 0.18), (1.6, 40, 100, 0.3)):
            crease(m, sleeves, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0048, "accent", 0.76)
        # Deep turned-back cuffs.
        _, path, radii, weights = limb(side)
        turned_ = facing(path[7] - path[6])
        r = radii[7] + 0.033
        m.loft([([path[7] + turned_ @ Vector(((r + g) * cos(a), (r + g) * sin(a), z)) for a in around(22)], weights[7]) for z, g in ((0.026, -0.014), (0.026, 0.006), (-0.034, 0.016), (-0.036, 0.004))], "accent", tone=[0.5, 0.88, 0.88, 0.7])
        for z, g in ((0.024, 0.008), (-0.034, 0.016)):
            ring(m, path[7] + turned_ @ Vector((0, 0, z)), r + g, r + g, 0.0050, weights[7], "trim", turned_, n=22, ink=0.002)
        for k in (0, 1):
            m.ball(on_arm(side, 7.0 - 0.10 * (1 - 2 * k), 78, r + 0.018), 0.0078, weights[7], "metal", sides=9, rows=5, ink=0.0018)
        # A broad pointed lapel, piped.
        inner_ = curve([(0, 0.142, 1.474), (side * 0.072, 0.122, 1.474), (side * 0.108, 0.046, 1.456), (side * 0.086, -0.044, 1.420), (side * 0.052, -0.098, 1.330),
                        (side * 0.052, -0.110, 1.205)], 18)
        outer_ = curve([(0, 0.176, 1.424), (side * 0.106, 0.146, 1.426), (side * 0.146, 0.046, 1.420), (side * 0.138, -0.050, 1.388), (side * 0.122, -0.098, 1.318),
                        (side * 0.058, -0.116, 1.195)], 18)
        lift = Vector((0, -0.012, 0.005))
        m.loft([([a, a + lift, a.lerp(b, 0.5) + lift * 1.6, b + lift, b], torso_weights) for a, b in zip(inner_, outer_)], "accent",
               ends=(True, True), tone=0.84, ink=FINE)
        rim = [b + lift for b in outer_]
        binding(m, rim, "trim", 0.0052)
        binding(m, [oval(TORSO, mix(1.005, 1.20, i / 6), side * gap, 0.035 + over_belt(mix(1.005, 1.20, i / 6))) for i in range(7)], "trim", 0.0060)
        binding(m, [tail(z, side * gap, 0.001) for z in (1.000, 0.94, 0.88, 0.82, 0.772)], "trim", 0.0060, weights=hang)
        for z in (1.180, 1.128, 1.076):
            button(m, cloth, t(35, z), "metal", 0.0108)
        # Pocket flaps on the skirts.
        patch(m, skirts, lambda u, v: tail(0.935 + v * 0.017 - 0.006 * (1 - abs(u)) * (v < 0), side * radians(62 + u * 17), 0.04), "accent", 0.86, 0.006, 5, 2)
        m.ball(oval(TORSO, 1.036, pi - side * radians(16), 0.069), (0.0095, 0.005, 0.0095), torso_weights, "metal", sides=10, rows=5, ink=0.0018)
        crease(m, cloth, [t(150, 1.300), t(142, 1.200), t(156, 1.080)], 0.0052, "accent", 0.78)
    # The split behind.
    crease(m, skirts, [tail(z, pi, 0.04) for z in (1.01, 0.90, 0.782)], 0.0040, "accent", 0.5, 0.0016, 8, 0.8)


def hood(m, paint_, lining):
    """A hood slumped behind the neck, lined."""
    chest = only("Spine2")
    for size, paint, tone, drop in ((1.0, paint_, 0.97, 0.0), (0.62, lining, 0.86, 0.017)):
        rings = []
        for k in range(32):
            a = k / 32 * 2 * pi
            behind = smooth((cos(a) + 0.35) / 1.2)
            mid = Vector((sin(a) * mix(0.098, 0.090, 1 - size), 0.046 + cos(a) * mix(0.090, 0.122, behind) * mix(0.86, 1, size), mix(1.424, 1.434, behind) + drop))
            out = Vector((sin(a), cos(a), 0))
            w, h = mix(0.026, 0.056, behind) * size, mix(0.027, 0.062, behind) * (size if size == 1 else 0.8)
            rings.append(([mid + out * (w * cos(b)) + Vector((0, 0, h * sin(b) - 0.016 * behind * max(cos(b), 0))) for b in around(12)], chest))
        rings.append(rings[0])
        first = len(m.faces)
        m.loft(rings, paint, tone=tone)
        if size == 1:
            hood = Cloth(m, first)
            crease(m, hood, [Vector((0, 0.19, 1.52)), Vector((0, 0.24, 1.44)), Vector((0, 0.20, 1.36))], 0.0020, paint_, 0.66, 0.0014, 8, 1.0)
            for g in (-1, 1):
                crease(m, hood, [Vector((g * 0.10, 0.17, 1.40)), Vector((g * 0.07, 0.22, 1.415)), Vector((g * 0.03, 0.25, 1.40))], 0.0054, paint_, 0.78)


def hem(m, paint, low, tall, grow, tone=1.0):
    first = len(m.faces)
    m.loft([([oval(TORSO, z, a, g) for a in around(36)], torso_weights)
            for z, g in ((low, grow - 0.012), (low + 0.002, grow), (low + tall, grow), (low + tall + 0.002, grow - 0.012))], paint, tone=tone, ink=FINE)
    return Cloth(m, first)


@part("top.striped")
def striped(m):
    """A sailor's tee in broad stripes, with a boat neck and a buttoned shoulder."""
    first = len(m.faces)
    cloth = bodice(m, "top", 4, 0.016, grow=0.014, low=1.012, puff=0.012, flare=0.018)
    arms = {side: (limb(side)[1][0], (limb(side)[1][3] - limb(side)[1][1]).normalized()) for side, _ in SIDES}

    def sleeve(p):
        """How far down the sleeve a point is; nothing for the body."""
        root, way = arms[1 if p.x > 0 else -1]
        return (p - root).dot(way) if abs(p.x) > mix(0.176, 0.128, smooth((p.z - 1.24) / 0.15)) else None
    # The body is cut level and the sleeves across, then every other band is dyed.
    for k in range(8):
        for d in (0.0, 0.026):
            m.cut(first, (0, 0, 1.044 + 0.054 * k + d), (0, 0, 1), lambda p: sleeve(p) is None)
            for side, _ in SIDES:
                root, way = arms[side]
                m.cut(first, root + way * (0.040 + 0.054 * k + d), way, lambda p: p.x * side > 0 and sleeve(p) is not None)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        far = sleeve(c)
        at_ = (c.z - 1.044) if far is None else far - 0.040
        if at_ > 0 and at_ % 0.054 < 0.026 and c.z < 1.425:
            m.paints[n] = "trim"
    cloth = Cloth(m, first)
    for side, _ in SIDES:
        cuff(m, side, 4, 0.026, 0.012, "trim", 0.008)
    neckline(m, "trim", 0.010, 0.010)
    for k in range(3):
        button(m, cloth, Vector((0.084 + 0.017 * k, 0.000 - 0.010 * k, 1.47 - 0.004 * k)), "metal", 0.0070)


@part("top.tank")
def tank(m):
    """Sleeveless, on two broad straps, with a scooped neck."""
    skin = bodice(m, "skin", 4, -0.003, grow=-0.004, faces=1500, folds=False, flare=0.0)
    first = len(m.faces)
    def brim(a):
        d = degrees(turn(a))
        # Low in front between the straps, high under them, low at the arms.
        return 1.300 + 0.070 * 2.718 ** (-((d - 36) / 15) ** 2) + 0.075 * 2.718 ** (-((d - 142) / 20) ** 2) - 0.035 * 2.718 ** (-((d - 90) / 26) ** 2) + 0.03 * smooth((d - 160) / 20)
    angles = around(56)
    rows = [0, 0.05, 0.14, 0.26, 0.4, 0.55, 0.7, 0.85, 1.0]
    fold = lambda z, a: 0.0034 * smooth((1.16 - z) / 0.1) * sin(z * 130 + 3 * abs(turn(a)))
    m.loft([*[([oval(TORSO, mix(1.012, brim(a), f), a, 0.015 + 0.012 * smooth(f / 0.12) * smooth((0.5 - f) / 0.3) + fold(mix(1.012, brim(a), f), a)) for a in angles], torso_weights) for f in rows], ([oval(TORSO, brim(a), a, -0.004) for a in angles], torso_weights)], "top")
    cloth = Cloth(m, first)
    binding(m, [oval(TORSO, brim(a), a, 0.013) for a in angles], "trim", 0.0065, closed=True)
    rumple(m, cloth, "top", 3)
    for side, _ in SIDES:
        line = curve([oval(TORSO, 1.355, side * radians(36), 0.013), oval(TORSO, 1.405, side * radians(40), 0.012), Vector((side * 0.088, 0.046, 1.460)),
                      oval(TORSO, 1.405, pi - side * radians(40), 0.012), oval(TORSO, 1.360, pi - side * radians(38), 0.013)], 14)
        line = [skin.on(p + (p - Vector((p.x * 0.4, 0.046, 1.36))).normalized() * 0.04, 0.008 if 0 < i < 14 else 0.016)[0] for i, p in enumerate(line)]
        m.tube(line, [(0.024, 0.006)] * 15, [torso_weights(p) for p in line], "top", sides=8, ink=FINE)
        for a in (8, 15, 22):
            crease(m, cloth, [oval(TORSO, brim(radians(a)) - d, side * radians(a), 0.05) for d in (0.010, 0.035, 0.060)], 0.0030, "top", 0.80)
    for z in (1.275, 1.235):
        button(m, cloth, oval(TORSO, z, 0, 0.05), "trim", 0.0075)
    crease(m, cloth, [oval(TORSO, z, 0, 0.05) for z in (1.296, 1.250, 1.212)], 0.0018, "top", 0.66, 0.0014, 5, 1.0)


@part("top.hoodie")
def hoodie(m):
    """A roomy hooded jacket, zipped, with ribbed cuffs and a pouch."""
    cloth = bodice(m, "accent", 9, 0.024, grow=0.026, low=1.000, faces=2800, over=True)
    rumple(m, cloth, "accent", 9, 0.78)
    armhole_seam(m, cloth, "accent")
    for side, _ in SIDES:
        ribs(m, side, 9, 0.016, 0.022, "trim", 0.013)
        # The pouch, its mouth slanting.
        patch(m, cloth, lambda u, v: oval(TORSO, 1.112 + v * 0.050, side * radians(mix(7, 50 - 15 * max(v, -0.3), (u + 1) / 2)), 0.08), "accent", 0.94, 0.007, 6, 5)
        stitches(m, cloth, [oval(TORSO, 1.112 + v * 0.050, side * radians(46 - 15 * max(v, -0.3)), 0.08) for v in (-0.85, -0.3, 0.3, 0.9)], "accent", 1.35, lift=0.0095)
        cord = [Vector((side * 0.030, -0.070, 1.424)), Vector((side * 0.038, -0.102, 1.372)), Vector((side * 0.034, -0.112, 1.318)), Vector((side * 0.038, -0.112, 1.280))]
        m.tube(curve(cord, 8), [0.0050] * 9, torso_weights, "white", sides=7, ink=0.002)
        m.tube([cord[3], cord[3] + Vector((side * 0.001, 0, -0.020))], [0.0066, 0.0060], torso_weights, "metal", sides=7, ink=0.0018)
        button(m, cloth, Vector((side * 0.032, -0.12, 1.408)), "metal", 0.0070)
    ribbed_hem(m, "trim", 0.992, 0.054, 0.063)
    # The zip: two tapes, teeth and a pull.
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.000, 1.400, (v + 1) / 2), radians(u * 4.6), 0.08), "white", 0.80, 0.004, 2, 14, 0.002)
    for i in range(26):
        p, out, blend = cloth.on(oval(TORSO, mix(1.000, 1.392, i / 25), radians(0.9 * (-1) ** i), 0.08), 0.0055)
        m.box(p, (0.0052, 0.0028, 0.0022), blend, "metal", facing(out), ink=0)
    p, out, blend = cloth.on(oval(TORSO, 1.350, 0, 0.08), 0.010)
    m.box(p, (0.0066, 0.0085, 0.004), blend, "metal", facing(out), ink=0.0018)
    m.box(p + Vector((0, -0.003, -0.022)), (0.0045, 0.014, 0.0028), blend, "metal", facing(out), ink=0.0018)
    hood(m, "accent", "trim")


def knitwear(m):
    """A thick plain jumper, for a pattern to go on: rolled neck, ribbed hem and cuffs."""
    cloth = bodice(m, "top", 8, 0.023, grow=0.024, low=1.000, faces=2500, over=True)
    ribbed_hem(m, "top", 0.990, 0.054, 0.062, 0.90)
    for side, _ in SIDES:
        ribs(m, side, 8, 0.018, 0.026, "top", 0.014, 0.88)
        for s, a, b, drop in ((4.2, 8, 96, 0.34), (4.9, -34, 58, 0.22), (5.6, 4, 84, -0.26)):
            crease(m, cloth, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0050, "top", 0.80)
    for z, r_, thick in ((1.438, 0.080, 0.021), (1.466, 0.074, 0.021)):
        first = len(m.faces)
        ring(m, (0, 0.045, z), r_, r_ * 0.96, thick, only("Spine2"), "top", ink=INK, tone=0.94, n=30)
        roll = Cloth(m, first)
        for k in range(26):
            a = k / 26 * 2 * pi
            out = Vector((sin(a), -cos(a), 0))
            mid = Vector((0, 0.045, z)) + out * (r_ + 0.05)
            crease(m, roll, [mid + Vector((0, 0, d)) for d in (-0.015, 0, 0.015)], 0.0018, "top", 0.78, 0.0012, 3, 0.6)
    return cloth


@part("top.sweater")
def sweater(m):
    """A thick knit with cables between bands of patterned wool."""
    cloth = knitwear(m)
    # Little diamonds across the chest, in two rows of coloured wool.
    for a in range(-72, 73, 12):
        if abs(a) < 54:
            c = oval(TORSO, 1.318, radians(a), 0.06)
            patch(m, cloth, lambda u, v: oval(TORSO, 1.318 + 0.017 * (v * (1 - abs(u))), radians(a + 4.6 * u), 0.06), "trim", 1.0, 0.0042, 4, 4, 0)
    for z in (1.350, 1.286):
        for a0 in (0, 180):
            line = [oval(TORSO, z, radians(a0 + b), 0.06) for b in (-54, -27, 0, 27, 54)]
            stitches(m, cloth, line, "band", 1.0, 0.014, 0.0040, 0.003)
    for a in (-34, 0, 34, 146, 180, 214):
        # Two strands that cross; the one in front hides the other.
        for g in (-1, 1):
            line = [oval(TORSO, mix(1.060, 1.262, i / 24), radians(a + g * 3.7 * sin(i * pi / 4)), 0.031 + over_belt(mix(1.060, 1.262, i / 24)) + 0.0035 * g * cos(i * pi / 4)) for i in range(25)]
            m.tube(line, [0.0074] * 25, [torso_weights(p) for p in line], "top", sides=6, tone=1.0, ink=0.0016)
        for g in (-1, 1):
            crease(m, cloth, [oval(TORSO, z, radians(a + g * 7.4), 0.06) for z in (1.062, 1.150, 1.262)], 0.0018, "top", 0.74, 0.0014, 8, 0.8)


@part("top.jacket")
def jacket(m):
    """A short working jacket with a pale fleece collar, worn open."""
    gap = radians(19)
    cloth = open_shell(m, "accent", 1.034, 1.418, 0.034, gap)
    shape = Mesh()
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        shape.tube(path[:9], [r_ + g for r_, g in zip(radii, (0.024, 0.030, 0.029, 0.026, 0.024, 0.025, 0.026, 0.028, 0.026))], weights[:9], "accent", sides=18)
    sleeves = m.fuse(shape, "accent", faces=1800, ease=6, crumple=crumpled(9, 0))
    angles = around(40, gap, 2 * pi - gap)
    first = len(m.faces)
    band = [([oval(TORSO, z, a, g) for a in angles], torso_weights) for z, g in ((0.996, 0.040), (0.998, 0.063), (1.040, 0.063), (1.042, 0.040))]
    m.loft([*band, band[0]], "accent", closed=False, tone=0.86, ink=FINE)
    low = Cloth(m, first)
    for z in (1.006, 1.033):
        for a in range(24, 336, 52):
            stitches(m, low, [oval(TORSO, z, radians(a + b), 0.08) for b in (0, 26, 51)], "accent", 1.6, 0.015, 0.0014)
    edging(m, 1.044, 1.410, 0.031, gap, "accent", 0.0065)
    # The collar: a roll of fleece.
    chest = only("Spine2")
    for side, _ in SIDES:
        path = curve([Vector((0, 0.128, 1.466)), Vector((side * 0.066, 0.108, 1.466)), Vector((side * 0.100, 0.044, 1.456)), Vector((side * 0.086, -0.040, 1.420)), Vector((side * 0.068, -0.090, 1.362))], 12)
        rnd = random.Random(3)
        m.tube(path, [(0.026 + 0.003 * rnd.random(), 0.018 + 0.003 * rnd.random()) for _ in path[:-1]] + [(0.014, 0.010)], chest, "top", sides=10, ink=FINE, tone=lambda p: 0.94 + 0.06 * sin(p.x * 400) * sin(p.z * 380))
        for i, p in enumerate(path[1:-1]):
            for k in range(3):
                o = Vector((p.x, p.y - 0.046, 0)).normalized()
                m.ball(p + o * (0.012 + 0.006 * (k - 1)) + Vector((0, -0.004, 0.012 - 0.013 * k)), 0.0125 + 0.002 * ((i + k) % 2), chest, "top", sides=8, rows=5, ink=0, tone=0.96 + 0.05 * ((i + k) % 2))
        for s, a, b, drop in ((4.2, 8, 96, 0.34), (4.9, -34, 58, 0.22), (5.6, 4, 84, -0.26), (6.6, 20, 88, 0.18), (7.3, -20, 50, -0.14), (1.6, 40, 100, 0.3)):
            crease(m, sleeves, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0048, "accent", 0.76)
        cuff(m, side, 9, 0.020, 0.018, "accent", 0.012, 0.86)
        m.ball(on_arm(side, 8, 70, limb(side)[2][8] + 0.040), 0.0070, limb(side)[3][8], "metal", sides=9, rows=5, ink=0.0018)
        t = lambda a, z: oval(TORSO, z, side * radians(a), 0.08)
        pocket(m, cloth, on_torso(47, 1.262, 15, 0.038, side, None, 0.08), "accent", 0.96, 0.006, 0.92, 1.6)
        # The seams that run from the pockets to the waist, topstitched.
        for a in (36, 58):
            crease(m, cloth, [t(a, 1.215), t(a - 1, 1.13), t(a - 4, 1.045)], 0.0018, "accent", 0.66, 0.0014, 8, 1.0)
            stitches(m, cloth, [t(a + 2.6, 1.215), t(a + 1.6, 1.13), t(a - 1.4, 1.045)], "accent", 1.6)
        stitches(m, cloth, [t(25, 1.37), t(25, 1.20), t(25, 1.05)], "accent", 1.6)
        for z in (1.330, 1.262, 1.194, 1.126, 1.062):
            button(m, cloth, t(21.5, z), "metal", 0.0076)
        crease(m, cloth, [t(118, 1.200), t(130, 1.150), t(126, 1.080)], 0.0050, "accent", 0.78)
        crease(m, cloth, [t(150, 1.345), t(150, 1.20), t(160, 1.05)], 0.0018, "accent", 0.66, 0.0014, 8, 1.0)
    crease(m, cloth, [oval(TORSO, 1.352, radians(a), 0.08) for a in (128, 180, 232)], 0.0018, "accent", 0.66, 0.0014, 12, 1.0)
    stitches(m, cloth, [oval(TORSO, 1.344, radians(a), 0.08) for a in (128, 180, 232)], "accent", 1.6)


@part("top.sailor")
def sailor(m):
    """A blouse with a square sailor collar and a knotted kerchief."""
    cloth = bodice(m, "top", 4, 0.020, grow=0.014, low=1.012, puff=0.012, flare=0.012)
    rumple(m, cloth, "top", 4)
    chest = torso_weights
    for side, _ in SIDES:
        cuff(m, side, 4, 0.022, 0.018, "accent", 0.010)
        _, path, radii, weights = limb(side)
        turned_ = facing(path[3] - path[2])
        ring(m, path[3], radii[3] + 0.041, radii[3] + 0.041, 0.0026, weights[3], "white", turned_, n=20, ink=0)
        inner = curve([Vector((side * 0.045, 0.098, 1.454)), Vector((side * 0.076, 0.046, 1.466)), Vector((side * 0.062, -0.022, 1.440)), oval(TORSO, 1.370, side * radians(20), 0.018), oval(TORSO, 1.292, side * radians(4), 0.018)], 15)
        outer = curve([oval(TORSO, 1.380, pi - side * radians(56), 0.022), Vector((side * 0.146, 0.062, 1.414)), oval(TORSO, 1.396, side * radians(60), 0.026), oval(TORSO, 1.345, side * radians(43), 0.026), oval(TORSO, 1.262, side * radians(5), 0.022)], 15)
        lift = Vector((0, -0.010, 0.006))
        m.loft([([a, a + lift, a.lerp(b, 0.5) + lift * 1.4, b + lift, b], chest) for a, b in zip(inner, outer)], "accent", ends=(True, True), ink=FINE)
        for f in (0.70, 0.86):
            rim = [a.lerp(b, f) + lift * 1.35 for a, b in zip(inner, outer)]
            m.tube(rim, [0.0030] * len(rim), [chest(p) for p in rim], "white", sides=6, ink=0)
        # The kerchief: two full loops and two tails.
        knot = oval(TORSO, 1.270, 0, 0.034)
        rings = []
        for x, h, d in ((0.006, 0.010, 0.010), (0.028, 0.022, 0.015), (0.054, 0.031, 0.017), (0.074, 0.028, 0.014), (0.084, 0.018, 0.007)):
            rings.append(([knot + Vector((side * x, -0.004 - d * bend(cos(a), 2.4) * 0.9, 0.16 * x + h * bend(sin(a), 2.4))) for a in around(12)], chest))
        m.loft(rings, "band", ends=(True, True), tone=[0.7, 0.88, 1, 1, 0.9], ink=FINE)
        m.tube(curve([knot, knot + Vector((side * 0.020, -0.010, -0.040)), knot + Vector((side * 0.036, -0.002, -0.085)), knot + Vector((side * 0.040, 0.002, -0.118))], 6),
               [(w, 0.005) for w in (0.009, 0.014, 0.018, 0.021, 0.023, 0.018, 0.004)], chest, "band", sides=8, ink=FINE, tone=0.93)
    m.box(oval(TORSO, 1.270, 0, 0.040), (0.014, 0.013, 0.017), chest, "band", soft=0.6, ink=FINE, tone=0.95)
    # The square flap behind.
    angles = [radians(a) for a in range(120, 241, 10)]
    rows = [(1.440, 0.008), (1.400, 0.028), (1.340, 0.029), (1.300, 0.029), (1.255, 0.030)]
    outer = [([oval(TORSO, z, a, g) for a in angles], chest) for z, g in rows]
    inner = [([oval(TORSO, z, a, g - 0.009) for a in angles], chest) for z, g in reversed(rows)]
    first = len(m.faces)
    m.loft([*outer, *inner, outer[0]], "accent", closed=False, ink=FINE)
    flap = Cloth(m, first)
    for z, reach in ((1.270, 55), (1.284, 51)):
        line = [oval(TORSO, 1.40, radians(180 - reach), 0.07), *(oval(TORSO, z, radians(180 + b), 0.07) for b in (-reach, -reach * 0.5, 0, reach * 0.5, reach)), oval(TORSO, 1.40, radians(180 + reach), 0.07)]
        for a, b in zip(line, line[1:]):
            crease(m, flap, [a, (a + b) / 2, b], 0.0026, "white", 1.0, 0.0022, 5, 1.0)


# --- shoes ------------------------------------------------------------------------------------

def footing(name):
    """The ankle on the ground, the way the foot points, and its side."""
    a, end = at(name + "Foot"), at(name + "Toe_End")
    out = end - a
    out.z = 0
    out.normalize()
    return Vector((a.x, a.y, 0)), out, Vector((out.y, -out.x, 0)), (end - a).to_2d().length


# along the foot from the heel (0) to the toe (1), half width, height
LAST = [(0.00, .020, .062), (0.03, .046, .092), (0.12, .060, .116), (0.28, .063, .130), (0.42, .065, .124),
        (0.54, .071, .108), (0.66, .078, .100), (0.77, .081, .099), (0.87, .076, .092), (0.94, .060, .079), (0.98, .038, .062),
        (1.00, .014, .048)]


def shoe(m, side, sole=0.030, bulk=1.0, cap=None, upper="shoes", heel_=0.014, rand="sole", thread=1.4, low=0.008):
    """An upper on a thick welted sole with a heel, bending at the ball of the foot."""
    name = "Left" if side > 0 else "Right"
    ground, out, across, reach = footing(name)
    heel, toe = -0.082, reach + 0.030
    ball_at = (at(name + "ToeBase") - at(name + "Foot")).to_2d().length

    def weigh(point):
        f = smooth(((point - ground).dot(out) - ball_at + 0.03) / 0.06)
        return {name + "Foot": 1 - f, name + "ToeBase": f}

    def middle(f):
        return ground + out * mix(heel, toe, f) - across * (0.006 * sin(pi * f) * side)

    first = len(m.faces)
    rings = []
    for f, w, h in LAST:
        section = []
        for k in range(18):
            a = k / 18 * 2 * pi
            up = max(sin(a), -0.25)
            section.append(middle(f) + across * (w * bulk * bend(cos(a), 2.5))
                           + Vector((0, 0, sole + (h - 0.004) * bulk * (up if up > 0 else up * 0.1) ** (1 if up <= 0 else 0.85))))
        rings.append((section, weigh))
    m.loft(rings, upper, ends=(True, True))
    skin = Cloth(m, first)
    if cap:
        # A reinforced toe.
        m.loft([([p + (p - middle(f)).normalized() * 0.007 + out * (0.008 * smooth((f - 0.8) / 0.15)) for p in points], blend)
                for (points, blend), (f, *_) in zip(rings, LAST) if f >= 0.76], cap, ends=(False, True), tone=0.96, ink=0.002)
    outline = [middle(f) + across * ((w + 0.008) * bulk) for f, w, _ in LAST]
    outline += [middle(f) - across * ((w + 0.008) * bulk) for f, w, _ in reversed(LAST)]
    center = sum(outline, Vector()) / len(outline)
    # It lifts a little at the toe, and rests on a separate heel.
    def spring(p):
        f = (p - ground).dot(out) / toe
        return 0.010 * smooth((f - 0.60) / 0.5)
    layers = [(low, 0.93), (low + 0.004, 1.0), (sole - 0.004, 1.0), (sole + 0.008, 0.965)]
    edge = len(m.faces)
    m.loft([([center + (p - center) * s + Vector((0, 0, z + spring(p) * (z < sole - 0.006))) for p in outline], weigh) for z, s in layers],
           rand, ends=(True, True), tone=[0.8, 1.0, 1.15, 1.25])
    if heel_:
        back = [middle(f) + across * ((w + 0.006) * bulk * g) for g, run in ((1, LAST[:4]), (-1, LAST[3::-1])) for f, w, _ in run]
        mid = sum(back, Vector()) / len(back)
        m.loft([([mid + (p - mid) * s + Vector((0, 0, z)) for p in back], only(name + "Foot")) for z, s in ((0.001, 0.94), (0.004, 1.0), (heel_, 1.0))], "sole", ends=(True, True), tone=0.8, ink=0.0022)
    if thread:
        welt = Cloth(m, edge)
        for g in (-1, 1):
            line = [middle(f) + across * ((w + 0.05) * bulk * g) + Vector((0, 0, sole - 0.002)) for f, w, _ in LAST[1:-1]]
            stitches(m, welt, line, rand, thread, 0.014, 0.0014, 0.0014)
    return name, middle, across, out, weigh, skin


def over_foot(middle, across, f, a, r=0.16):
    """A point outside the shoe: `a` is 0 at its left, 90 on top."""
    return middle(f) + across * (r * cos(radians(a))) + Vector((0, 0, 0.034 + r * sin(radians(a))))


def strap(m, middle, across, weigh, f, width, height, paint, buckle=None, side=1):
    """A band over the top of the shoe."""
    line = [middle(f) + across * (width * cos(a)) + Vector((0, 0, 0.034 + height * sin(a) ** 0.85))
            for a in (pi * k / 12 for k in range(13))]
    along = (middle(1) - middle(0)).normalized()
    first = len(m.faces)
    m.tube(line, [(0.0135, 0.005)] * 13, [weigh(p) for p in line], paint, sides=8, ink=0.0022, across=along)
    if buckle:
        a = radians(52 if side > 0 else 128)
        point = middle(f) + across * ((width + 0.006) * cos(a)) + Vector((0, 0, 0.040 + height * sin(a) ** 0.85))
        turned_ = facing(point - middle(f) - Vector((0, 0, 0.05)))
        frame = [point + turned_ @ Vector((0.017 * bend(cos(t), 5), 0.017 * bend(sin(t), 5), 0)) for t in around(14)]
        m.tube([*frame, frame[0]], [0.0042] * 15, weigh, buckle, sides=6, ends=(False, False), ink=0.0018)
        m.tube([point + turned_ @ Vector((x, 0, 0.003)) for x in (-0.017, 0, 0.015)], [0.0030] * 3, weigh, buckle, sides=6, ink=0.0014)


def laces(m, skin, middle, across, weigh, spots, paint="lace", bow=True, thick=0.0048):
    """Crossed laces between brass eyes, tied in a bow."""
    pairs = []
    for f, spread in spots:
        pairs.append([skin.on(over_foot(middle, across, f, 90 + g * spread), 0.004) for g in (-1, 1)])
        for p, out, _ in pairs[-1]:
            m.ball(p, (0.0066, 0.0066, 0.003), weigh, "metal", facing(out), sides=8, rows=4, ink=0.0014)
    for low, high in zip(pairs, pairs[1:]):
        for g in (0, 1):
            a, b = low[g], high[1 - g]
            mid = skin.on((a[0] + b[0]) / 2 + Vector((0, 0, 0.05)), 0.0065 + 0.002 * g)[0]
            m.tube([a[0], mid, b[0]], [thick] * 3, weigh, paint, sides=6, ink=0.0016)
    if bow:
        a, b = pairs[0][0][0], pairs[0][1][0]
        tie_bow(m, (a + b) / 2 + Vector((0, 0, 0.007)), (b - a).normalized(), (middle(1) - middle(0)).normalized(), weigh, paint, thick)


def tie_bow(m, knot, across, down, weights, paint, thick=0.0048, size=1.0):
    """Two loops and two ends of cord."""
    up = across.cross(down)
    up = up if up.z > 0 else -up
    for g in (-1, 1):
        loop = [knot, knot + across * (g * 0.022 * size) + up * 0.010 * size - down * 0.008 * size, knot + across * (g * 0.040 * size) + up * 0.002, knot + across * (g * 0.026 * size) + down * 0.010 * size, knot]
        m.tube(curve(loop, 10), [thick] * 11, weights, paint, sides=6, ink=0.0016)
        m.tube([knot, knot + across * (g * 0.012 * size) + down * 0.018 * size, knot + across * (g * 0.022 * size) + down * 0.036 * size - up * 0.006], [thick, thick, thick * 0.8], weights, paint, sides=6, ink=0.0016)
    m.ball(knot + up * 0.002, thick * 1.5, weights, paint, sides=8, rows=5, ink=0.0016)


def shaft(m, side, out, rows, paint="shoes", faces=620, slack=0.0035):
    """The leg of a boot, a little crumpled at the ankle."""
    shin = leg_weights(*leg(side))
    shape = Mesh()
    shape.tube([down_leg(side, z) + out * (0.004 if z > 0.1 else 0.012) for z, _ in rows], [r for _, r in rows],
               [shin(Vector((0, 0, z))) for z, _ in rows], paint, sides=18)
    return m.fuse(shape, paint, voxel=0.009, rounds=3, faces=faces,
                  crumple=lambda p: slack * 2.718 ** (-((p.z - 0.150) / 0.040) ** 2) * sin(p.z * 210 + 10 * p.y)), shin


@part("shoes.boots")
def boots(m):
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.036, 1.08, "shoes")
        leather, shin = shaft(m, side, out, [(0.075, .056), (0.130, .063), (0.190, .066), (0.260, .070), (0.325, .077)])
        # The top folded down, pale inside.
        first = len(m.faces)
        rows = ((0.018, -0.016), (0.020, 0.000), (0.014, 0.008), (-0.030, 0.016), (-0.034, 0.010), (-0.030, 0.0))
        m.loft([([down_leg(side, 0.326 + dz) + Vector((side * 0.004 + (0.078 + g) * cos(a), (0.078 + g) * sin(a), 0.006 * cos(a + 1.57) * (dz < 0))) for a in around(24)], shin) for dz, g in rows],
               "leather", tone=[0.5, 1.15, 1.25, 1.2, 0.9, 0.6])
        fold = Cloth(m, first)
        for a in range(0, 360, 90):
            stitches(m, fold, [on_leg(side, 0.306, a + b, 0.16) for b in (0, 45, 88)], "leather", 1.7, 0.014, 0.0014)
        # Laces up the shin, over a tongue.
        eyes_ = []
        for z in (0.160, 0.195, 0.230, 0.265):
            row = [leather.on(down_leg(side, z) + out * 0.14 + across * (g * 0.052), 0.004) for g in (-1, 1)]
            eyes_.append(row)
            for p, o, _ in row:
                m.ball(p, (0.0066, 0.0066, 0.003), shin, "metal", facing(o), sides=8, rows=4, ink=0.0014)
        for low, high in zip(eyes_, eyes_[1:]):
            for g in (0, 1):
                a, b = low[g][0], high[1 - g][0]
                mid = leather.on((a + b) / 2 + out * 0.05, 0.006 + 0.002 * g)[0]
                m.tube([a, mid, b], [0.0048] * 3, shin, "lace", sides=6, ink=0.0016)
        top = (eyes_[-1][0][0] + eyes_[-1][1][0]) / 2 + out * 0.012
        tie_bow(m, top, across, Vector((0, 0, -1)), shin, "lace", 0.0048, 1.1)
        for g in (-1, 1):
            crease(m, leather, [down_leg(side, z) + out * 0.13 + across * (g * 0.074) for z in (0.120, 0.200, 0.290)], 0.0020, "shoes", 0.62, 0.0014, 8, 1.0)
        # Toe cap and heel seams, and the strap over the foot.
        for f, d in ((0.72, 0.0),):
            crease(m, skin, [over_foot(middle, across, f - 0.04 * abs(cos(radians(a))), a) for a in (12, 50, 90, 130, 168)], 0.0024, "shoes", 0.55, 0.0014, 12, 1.0)
            stitches(m, skin, [over_foot(middle, across, f + 0.025 - 0.04 * abs(cos(radians(a))), a) for a in (12, 50, 90, 130, 168)], "shoes", 1.6)
        for a in (24, 156):
            crease(m, skin, [over_foot(middle, across, f, b) for f, b in ((0.10, a if a < 90 else a), (0.18, mix(a, 90, 0.35)), (0.26, mix(a, 90, 0.75)))], 0.0020, "shoes", 0.60, 0.0014, 6, 1.0)
        crease(m, skin, [over_foot(middle, across, 0.82, 116), over_foot(middle, across, 0.88, 104), over_foot(middle, across, 0.92, 84)], 0.0065, "shoes", 1.35, 0.0014)
        strap(m, middle, across, weigh, 0.55, 0.082, 0.118, "leather", "metal", side)


@part("shoes.sneakers")
def sneakers(m):
    """High canvas tops with a rubber toe, a striped sole and a star at the ankle."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.038, 1.0, "white", heel_=0, rand="white", thread=None)
        foot = only(name + "Foot")
        shin_ = leg_weights(*leg(side))
        a = at(name + "Foot")
        ankle = Vector((a.x, a.y, 0))
        first = len(m.faces)
        m.tube([ankle + Vector((0, 0, z)) + out * d for z, d in ((0.080, 0.006), (0.125, 0.003), (0.158, 0), (0.186, -0.002))],
               [0.058, 0.057, 0.057, 0.059], foot, "shoes", ends=(True, False), sides=20)
        top = Cloth(m, first)
        ring(m, ankle + Vector((0, 0, 0.186)), 0.057, 0.057, 0.008, foot, "shoes", tone=0.84, n=22)
        m.tube([down_leg(side, 0.176), down_leg(side, 0.228)], [0.050, 0.053], shin_, "white")
        ring(m, down_leg(side, 0.228), 0.051, 0.051, 0.008, shin_, "white", n=20)
        ring(m, down_leg(side, 0.206), 0.0525, 0.0525, 0.0040, shin_, "band", n=20, ink=0)
        # The coloured line round the rubber.
        line = [middle(f) + across * ((w + 0.0085) * g) + Vector((0, 0, 0.026)) for g, run in ((1, LAST), (-1, LAST[::-1])) for f, w, _ in run]
        m.tube([*line, line[0]], [0.0030] * (len(line) + 1), weigh, "band", sides=5, ends=(False, False), ink=0)
        laces(m, skin, middle, across, weigh, ((0.36, 24), (0.45, 25), (0.54, 25), (0.62, 24)), "white")
        for g in (-1, 1):
            crease(m, skin, [over_foot(middle, across, f, 90 + g * b) for f, b in ((0.66, 34), (0.50, 36), (0.32, 40))], 0.0018, "shoes", 0.62, 0.0014, 8, 1.0)
        # The star, on the outer side.
        p, o, _ = top.on(ankle + across * (0.10 * (1 if across.x * side > 0 else -1)) + Vector((0, 0, 0.142)), 0.003)
        turned_ = facing(o)
        m.ball(p, (0.022, 0.022, 0.003), foot, "white", turned_, sides=14, rows=3, ink=0.0014)
        star = [p + o * 0.004 + turned_ @ Vector((r_ * sin(k * pi / 5), r_ * cos(k * pi / 5), 0)) for k in range(10) for r_ in ((0.015 if k % 2 == 0 else 0.0065),)]
        m.add([p + o * 0.0048, *star], [(0, 1 + k, 1 + (k + 1) % 10) for k in range(10)], foot, "band", 1.0, 0)
        m.box(ankle - out * 0.062 + Vector((0, 0, 0.150)), (0.010, 0.006, 0.034), foot, "white", facing(across, (1, 0, 0)), ink=0.0016)


@part("shoes.wellies")
def wellies(m):
    """Rubber boots to just under the knee, shining."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.036, 1.10, heel_=0.016, thread=None)
        rubber, shin = shaft(m, side, out, [(0.075, .060), (0.130, .068), (0.200, .071), (0.280, .076), (0.360, .083), (0.395, .087)], faces=700, slack=0.0045)
        ring(m, down_leg(side, 0.396) + Vector((side * 0.004, 0, 0)), 0.085, 0.085, 0.009, shin, "band", facing(down_leg(side, 0.42) - down_leg(side, 0.36)), n=26, tall=0.016)
        ring(m, down_leg(side, 0.366) + Vector((side * 0.004, 0, 0)), 0.083, 0.083, 0.0040, shin, "band", facing(down_leg(side, 0.42) - down_leg(side, 0.36)), n=26, ink=0.0016)
        # Light on the rubber.
        crease(m, rubber, [on_leg(side, z, -34) for z in (0.345, 0.285, 0.225)], 0.0085, "shoes", 1.7, 0.0014)
        crease(m, rubber, [on_leg(side, z, -16) for z in (0.340, 0.310, 0.285)], 0.0042, "shoes", 1.7, 0.0014)
        crease(m, skin, [over_foot(middle, across, f, a) for f, a in ((0.74, 122), (0.84, 114), (0.92, 96))], 0.0090, "shoes", 1.7, 0.0014)
        for g in (-1, 1):
            crease(m, rubber, [down_leg(side, 0.155) + out * 0.10 + across * (g * 0.07), down_leg(side, 0.140) + out * 0.14 + across * (g * 0.03), down_leg(side, 0.150) + out * 0.14 - across * (g * 0.01)], 0.0050, "shoes", 0.70)
        # A pull strap and buckle at the outside.
        o = 1 if across.x * side > 0 else -1
        patch(m, rubber, lambda u, v: down_leg(side, 0.330 + v * 0.012) + across * (o * 0.14) + out * (0.06 * u), "band", 0.92, 0.005, 4, 1, 0.0018)
        m.box(rubber.on(down_leg(side, 0.330) + across * (o * 0.14), 0.009)[0], (0.012, 0.014, 0.004), shin, "metal", facing(across * o), ink=0.0018)
        crease(m, skin, [over_foot(middle, across, 0.76, a) for a in (8, 50, 90, 130, 172)], 0.0060, "band", 1.0, 0.0024, 12, 1.0)


@part("shoes.loafers")
def loafers(m):
    """Slip-ons with a penny strap, over a ribbed sock."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.026, 0.96, heel_=0.016)
        foot, a = only(name + "Foot"), at(name + "Foot")
        ankle = Vector((a.x, a.y, 0))
        shin_ = leg_weights(*leg(side))
        for k, (z0, z1, r0, r1) in enumerate(((0.112, 0.198, 0.048, 0.053),)):
            zs = [mix(z0, z1, i / 6) for i in range(7)]
            m.loft([([down_leg(side, z) * 1 + Vector(((mix(r0, r1, i / 6) + 0.0014 * cos(j * pi)) * cos(t), (mix(r0, r1, i / 6) + 0.0014 * cos(j * pi)) * sin(t), 0)) for j, t in enumerate(around(40))], shin_) for i, z in enumerate(zs)], "white")
        ring(m, down_leg(side, 0.198), 0.051, 0.051, 0.009, shin_, "white", tone=0.95, n=22)
        ring(m, down_leg(side, 0.176), 0.0540, 0.0540, 0.0034, shin_, "band", n=22, ink=0)
        ring(m, ankle + Vector((0, 0, 0.110)) + out * 0.010, 0.056, 0.060, 0.008, foot, "shoes", tone=0.8, n=24)
        # The raised apron over the toes, and the strap with its slot.
        crease(m, skin, [over_foot(middle, across, f, b) for f, b in ((0.50, 34), (0.70, 44), (0.86, 66), (0.89, 90), (0.86, 114), (0.70, 136), (0.50, 146))], 0.0036, "shoes", 0.60, 0.0018, 20, 1.0)
        stitches(m, skin, [over_foot(middle, across, f, b) for f, b in ((0.52, 42), (0.70, 52), (0.82, 72), (0.845, 90), (0.82, 108), (0.70, 128), (0.52, 138))], "shoes", 1.6)
        strap(m, middle, across, weigh, 0.52, 0.074, 0.110, "shoes", None)
        p, o, _ = skin.on(over_foot(middle, across, 0.52, 90), 0.012)
        m.ball(p, (0.013, 0.007, 0.003), weigh, "shoes", facing(o), sides=10, rows=3, tone=0.45, ink=0)
        m.ball(p + o * 0.002, (0.006, 0.006, 0.003), weigh, "metal", facing(o), sides=10, rows=3, ink=0)
        crease(m, skin, [over_foot(middle, across, 0.90, 128), over_foot(middle, across, 0.94, 112), over_foot(middle, across, 0.955, 92)], 0.0055, "shoes", 1.5, 0.0014)


@part("shoes.sandals")
def sandals(m):
    """Bare toes on a cork sole, under two buckled straps."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.030, 0.80, upper="skin", heel_=0, rand="leather")
        a = at(name + "Foot")
        big = 1 if across.x * side < 0 else -1
        # The toes are drawn, the big one widest.
        for x in (0.016, -0.008, -0.028, -0.046):
            p = middle(1.05) + across * (big * x)
            crease(m, skin, [p + Vector((0, 0, 0.040)), p + Vector((0, 0, 0.066)), p + Vector((0, 0, 0.100)) - out * 0.012], 0.0024, "skin", 0.62, 0.0014, 6, 0.4)
        m.tube([Vector((a.x, a.y, 0.07)), Vector((a.x, a.y, 0.12))], [0.046, 0.043], only(name + "Foot"), "skin")
        ring(m, Vector((a.x, a.y, 0.118)) + out * 0.002, 0.048, 0.048, 0.006, only(name + "Foot"), "shoes", tall=0.012, n=22)
        m.box(Vector((a.x, a.y, 0.118)) + across * (-big * 0.054), (0.012, 0.013, 0.004), only(name + "Foot"), "metal", facing(across), ink=0.0018)
        for f, w, h in ((0.46, 0.060, 0.102), (0.72, 0.070, 0.086)):
            strap(m, middle, across, weigh, f, w, h, "shoes", "metal" if f < 0.6 else None, -big)


# --- hair -------------------------------------------------------------------------------------
# Built from locks an artist drew: scripts/hair-locks.npz holds the hair of the VRoid Project's HairSample_Male and
# HairSample_Female (CC0), one lock at a time. Styles take groups of those locks, raise, lengthen, wave or move them,
# and add new locks of the same make with `tress`. hair-shine.png is the matching painted sheen, in greys.
LOCKS = np.load(ROOT / "scripts/hair-locks.npz")
SHINE = ROOT / "scripts/hair-shine.png"


# An unshaded spot in it, for beards and brows.
PLAIN = (0.3, 0.58)
# A white spot that fades to clear, for blushes.
GLOW = ROOT / "scripts/blush.png"


def warp(p, sex):
    """Carries a point from the artist's head to ours, matching crown, eyes and chin."""
    x, y, z = (p[..., 0], p[..., 1], p[..., 2])
    eye, top, chin = (1.604, 1.757, 1.496) if sex == "M" else (1.4805, 1.632, 1.389)
    Z = np.where(z > eye, 1.628 + (z - eye) * (1.936 - 1.628) / (top - eye), 1.628 + (z - eye) * (1.628 - 1.462) / (eye - chin))
    Y = np.where(y > 0.01, 0.06 - (y - 0.01) * 2.22, 0.06 + (0.01 - y) * 2.08)
    if sex == "F":
        # Her fringe slopes straight from the crown to the brow; ours rounds over the forehead.
        Y = Y - 0.036 * np.sin(np.clip((Z - 1.70) / 0.25, 0, 1) * pi) * np.clip((y + 0.005) / 0.05, 0, 1)
    return np.stack([-x * 2.32, Y, Z], -1)


def locks(sex):
    """Every lock of the male (`M`) or female (`F`) sample: points, texture places and faces."""
    v, uv, lk, f = (LOCKS[sex + k] for k in ("v", "uv", "lock", "faces"))
    w = warp(v, sex)
    out = []
    for i in range(lk.max() + 1):
        ix = np.where(lk == i)[0]
        m = {a: b for b, a in enumerate(ix)}
        fs = [[m[a] for a in q] for q in f if q[0] in m]
        out.append(dict(p=w[ix], uv=uv[ix], f=fs, raw=v[ix], mat=int(LOCKS[sex + "mat"][[k for k, q in enumerate(f) if q[0] in m][0]])))
    return out


def weld(l):
    """Joins the seams of a lock so its outline has no splits."""
    key = {}
    mp = []
    keep = []
    for i, p in enumerate(np.round(l["p"], 5)):
        t = tuple(p)
        if t not in key:
            key[t] = len(keep)
            keep.append(i)
        mp.append(key[t])
    fs = []
    for q in l["f"]:
        r = list(dict.fromkeys((mp[a] for a in q)))
        if len(r) > 2:
            fs.append(r)
    return dict(l, p=l["p"][keep], uv=l["uv"][keep], f=fs)


def bearing(p):
    """Degrees round the head: 0 in front, left positive."""
    return degrees(atan2(p[0], -(p[1] - 0.06)))


_L = {}


def group(sex, name):
    """Copies of the locks in one group. `M`: fringe side back nape ahoge. `F`: fringe side gather tail."""
    if sex not in _L:
        g = {}
        for l in locks(sex):
            if l["mat"]:
                continue
            v = l["uv"][:, 1]
            tip = l["p"][v.argmin()]
            root = l["p"][v > v.max() - 0.02].mean(0)
            l["tip"], l["root"] = (tip, root)
            a = abs(bearing(tip))
            r = l["raw"]
            mx = abs(r[:, 0]).max()
            if sex == "M":
                k = "ahoge" if r[:, 2].max() > 1.7745 and tip[2] > 1.9 else "fringe" if a < 62 else "side" if a < 112 else "nape" if tip[2] < 1.6 and np.abs(l["p"][:, 0]).max() < 0.4 and (l["p"][:, 1].max() < 0.262) else "back"
            else:
                if r[:, 2].max() > 1.655:
                    continue
                k = "tail" if abs(root[0]) > 0.1 and mx > 0.118 else "gather" if r[:, 1].min() < -0.034 else "fringe" if a < 48 else "side"
            if sex == "F" and k in ("side", "fringe") and (tip[2] > 1.74):
                continue
            g.setdefault(k, []).append(l)
        _L[sex] = g
    return [dict(l, p=l["p"].copy()) for l in _L[sex][name]]


def along(l):
    """How far down the lock each point is: 0 at the root, 1 at the tip."""
    v = l["uv"][:, 1]
    return 1 - v / max(v.max(), 1e-06)


def clear(l, lift=0.004):
    """Moves a lock out of the head wherever it sinks in."""
    p = l["p"]
    lv = l["uv"][:, 1].round(3)
    for t in np.unique(lv):
        ix = np.where(lv == t)[0]
        q = p[ix]
        mid = q.mean(0)
        if mid[2] > 1.9 or mid[2] < 1.45:
            continue
        a = atan2(mid[0], -(mid[1] - 0.052))
        s = skin_at(a, min(max(mid[2], 1.48), 1.93))
        d = np.array([s.x, s.y - 0.052])
        R = np.hypot(*d)
        d = d / R
        inner = ((q[:, :2] - [0, 0.052]) @ d).min()
        need = R + lift - inner
        need *= smooth((1.9 - mid[2]) / 0.12)
        if 0 < need < 0.06:
            p[ix, :2] += d * need
    return l


def put(m, ls, ink=0.004):
    for l in ls:
        l = weld(clear(l))
        m.add([Vector(p) for p in l["p"]], l["f"], fall, "hair", 1.0, ink, uv=l["uv"])


def hair_at(a, e, lift=0.0, hangs=0.0):
    """Over the skull at bearing `a` (0 the front, left positive) and elevation `e`, in degrees.
    `hangs` lets hair below the widest part fall straight rather than hug the jaw."""
    a, e = (radians(a), radians(e))
    flat = cos(e)
    if e < 0:
        flat = mix(flat, 1.0, hangs)
    return SKULL + Vector((sin(a) * flat * (SPAN.x + lift), -cos(a) * flat * (SPAN.y + lift), sin(e) * (SPAN.z + lift)))


def ribbon(m, path, wide, thick=None, paint="hair", tone=1.0, blunt=0.0, start=0.55, point=2.4, ink=INK, shine=1.0):
    """One lock of hair along `path`: a rounded blade, ridged down the middle, that narrows to its tip.
    `point` is how late it narrows, and `blunt` how wide it ends."""
    thick = thick or wide * 0.46
    count = len(path) - 1
    verts, tones, last = [], [], None
    for i, p in enumerate(path):
        f = i / count
        along = (path[min(i + 1, count)] - path[max(i - 1, 0)]).normalized()
        # Flat against the head; where the lock points straight out, it keeps the way it was facing.
        out = (p - Vector((SKULL.x, SKULL.y, SKULL.z if p.z >= SKULL.z else p.z))).normalized()
        up = out - along * out.dot(along)
        lies = smooth((up.length - 0.30) / 0.35) if last else 1.0
        up = up.normalized() if up.length > 1e-4 else along.orthogonal().normalized()
        if last:
            up = up * lies + (last - along * last.dot(along)) * (1 - lies)
            up = up.normalized() if up.length > 1e-4 else along.orthogonal().normalized()
        last = up
        across = along.cross(up)
        full = (start + (1 - start) * smooth(f / 0.40)) * max(1 - f ** point, blunt) ** 0.85
        w, t = wide * max(full, 0.035), thick * max(full, 0.05)
        verts += [p + across * (w * x) + up * (t * y)
                  for x, y in ((-1, -0.15), (-0.60, 0.68), (0.06, 1.0), (0.64, 0.64), (1, -0.15), (0, -0.6))]
        # Painted: dark partings at the edges, and a bright band where the crown turns to the light.
        high = (p.z - SKULL.z) / SPAN.z
        bright = shine * smooth((0.17 - abs(high - 0.46)) / 0.06)
        if p.z < 1.52:
            bright = shine * 0.7 * smooth((0.030 - abs(p.z - 1.36)) / 0.018)
        base = mix(0.56, 0.68, smooth(f * 2)) * tone
        tones += [base * 0.74, min(base + 0.22 * bright, 1), min(base * 1.06 + 0.42 * bright, 1), base, base * 0.76, 0.50]
    faces = [(r * 6 + k, r * 6 + (k + 1) % 6, (r + 1) * 6 + (k + 1) % 6, (r + 1) * 6 + k)
             for r in range(count) for k in range(6)]
    faces += [tuple(range(6)), tuple(range(count * 6, count * 6 + 6))]
    m.add(verts, faces, fall, paint, tones, ink)


def fall(point):
    """Hair past the shoulders goes partly with the back."""
    low = 0.75 * smooth((1.47 - point.z) / 0.2)
    return {"Head": 1 - low, "Spine2": low}
CROWN_AT = (14, 74)


def over(a, z, puff, pole=CROWN_AT, kick=0.0, curl=0.0, wave=0.0, tuck=0.0, count=14, sink=0.0):
    """The way hair falls at bearing `a`: from the crown, over the dome, then straight down to height `z`.
    `kick` turns the end outward, `curl` round the head, `tuck` draws it in under the widest part."""
    wide, deep, tall = (SPAN.x + puff, SPAN.y + puff, SPAN.z + puff + 0.018)

    def place(bearing, e, extra=0.0):
        b, e = (radians(bearing), radians(e))
        return Vector((sin(b) * cos(e) * (wide + extra), -cos(b) * cos(e) * (deep + extra), sin(e) * (tall + extra)))
    root, side = (place(*pole), place(a, 0))
    unit = lambda v: Vector((v.x / wide, v.y / deep, v.z / tall)).normalized()
    begin, end = (unit(root), unit(side))
    arc = begin.angle(end) * (wide + tall) / 2
    below = SKULL.z - z
    if below < 0:
        stop = 1.0
        for k in range(1, 41):
            if begin.slerp(end, k / 40).z * tall < -below:
                stop = k / 40
                break
        whole, arc_share = (arc * stop, stop)
    else:
        whole, arc_share = (arc + below, 1.0)
    path = []
    for i in range(count + 1):
        f = i / count
        run = f * whole
        late = smooth((f - 0.62) / 0.38)
        turned = radians(curl * late ** 1.5 + wave * sin(f * f * 7.5) * smooth((f - 0.25) / 0.35))
        if run <= arc:
            v = begin.slerp(end, run / arc)
            p = Vector((v.x * wide, v.y * deep, v.z * tall))
        else:
            fallen = run - arc
            p = Vector((side.x, side.y, -fallen)) * 1
            shrink = 1 - tuck * smooth(fallen / 0.26)
            p.x, p.y = (p.x * shrink, p.y * shrink)
        flat = Vector((p.x, p.y, 0))
        p += (flat.normalized() if flat.length > 0.0001 else flat) * (kick * late ** 1.6)
        p.x, p.y = (p.x * cos(turned) - p.y * sin(turned), p.x * sin(turned) + p.y * cos(turned))
        p.z -= sink * (1 - smooth(f / 0.3))
        path.append(SKULL + p)
    return path


# ---- restyling the artist's locks
def lift_front(l, k=0.8, ref=1.8):
    """Shortens what hangs below `ref`, to keep a fringe out of the eyes."""
    p = l["p"]
    z = p[:, 2]
    p[:, 2] = np.where(z < ref, ref + (z - ref) * k, z)
    return l


def extend(l, drop=0.0, wave=0.0, turns=1.5, flare=0.0, tuck=0.0, puff=0.0, phase=None, start=0.3):
    """Longer by `drop`, rippled by `wave`, thrown out at the end by `flare` or turned under by `tuck`."""
    p = l["p"]
    s = along(l)
    f = np.clip((s - start) / (1 - start), 0, 1)
    e = f * f * (3 - 2 * f)
    d = p[:, :2] - [0, 0.06]
    d = d / np.maximum(np.hypot(d[:, 0], d[:, 1]), 1e-06)[:, None]
    side = np.stack([-d[:, 1], d[:, 0]], 1)
    ph = phase if phase is not None else bearing(l["tip"]) * 0.11
    p[:, 2] -= drop * f ** 1.15
    p[:, :2] += d * (flare * f ** 2.2 - tuck * f ** 3 + puff * np.sin(np.clip(s, 0, 1) * pi))[:, None]
    w = wave * e
    p[:, :2] += side * (w * np.sin(f * turns * 2 * pi + ph))[:, None] + d * (w * 0.6 * np.cos(f * turns * 2 * pi + ph))[:, None]
    low = p[:, 2] < 1.47
    back = np.clip((p[:, 1] - 0.03) / 0.06, 0, 1)
    p[:, 1] = np.where(low, p[:, 1] + np.maximum(0, 0.176 - p[:, 1]) * back * np.clip((1.47 - p[:, 2]) / 0.05, 0, 1), p[:, 1])
    return l


def turned(l, root, yaw=0.0, size=1.0, about=None):
    """The lock moved so its root sits at `root`, turned by `yaw` degrees."""
    r = l["root"] if about is None else np.array(about)
    q = (l["p"] - r) * size
    c, s_ = (cos(radians(yaw)), sin(radians(yaw)))
    l["p"] = np.stack([q[:, 0] * c - q[:, 1] * s_, q[:, 0] * s_ + q[:, 1] * c, q[:, 2]], 1) + np.array(root)
    return l
_scalp = []


def scalp(d, lift=0.0):
    if not _scalp:
        t = Mesh()
        t.loft([(p, H) for p in head_rings("soft")], "skin", ends=(True, True))
        _scalp.append(BVHTree.FromPolygons(t.verts, t.faces))
    c = Vector((0, 0.07, 1.7))
    d = Vector(d).normalized()
    h = _scalp[0].ray_cast(c + d * 0.6, -d)[0]
    return h + d * lift


def tress(m, path, wide, thick=0.36, grow=0.22, point=1.5, ink=0.004, seed=0, out=None, full=0.45, v=(1.0, 0.0), blunt=0.03, weights=None):
    """One lock along `path`: a flattened hexagon like the artist"s, swelling from the root and drawn to a point."""
    P = [Vector(p) for p in path]
    n = len(P) - 1
    rnd = random.Random(seed)
    u0 = rnd.random() * 0.6
    vs = []
    uv = []
    fs = []
    for i, p in enumerate(P):
        t = i / n
        w = wide * (mix(full, 1, smooth(t / grow)) if t < grow else max((1 - ((t - grow) / (1 - grow)) ** (point * 1.6)) ** 0.85 if t < 1 else 0, blunt))
        al = (P[min(i + 1, n)] - P[max(i - 1, 0)]).normalized()
        o = out(p) if out else p - Vector((0, 0.06, min(p.z, 1.72)))
        o = (o - al * o.dot(al)).normalized()
        s_ = al.cross(o)
        for k, (x, y) in enumerate(((-1, 0), (-0.55, 0.75), (0.0, 1.0), (0.55, 0.75), (1, 0), (0, -0.55))):
            vs.append(p + s_ * (x * w / 2) + o * (y * w * thick / 2))
            uv.append((u0 + (k / 4 if k < 5 else 0.5) * 0.34, mix(v[0], v[1], t)))
    for i in range(n):
        for k in range(6):
            a = i * 6 + k
            b = i * 6 + (k + 1) % 6
            fs.append((a, b, b + 6, a + 6))
    fs += [tuple(range(6)), tuple(range(n * 6, n * 6 + 6))]
    m.add(vs, fs, weights or fall, "hair", 1.0, ink, uv=uv)


def swirl(m, c, size, turn_=None, seed=0, ink=0.0045, v=(0.72, 0.46), weights=None):
    """A ball of wound hair."""
    b = Mesh()
    b.ball(c, size, H, "hair", turn_, sides=16, rows=9)
    n = len(b.verts)
    u0 = random.Random(seed).random()
    m.add(b.verts, b.faces, weights or fall, "hair", 1.0, ink, uv=[(u0 + i // 16 / 10 * 0.8, mix(v[0], v[1], 0.5 + 0.5 * cos(i % 16 / 16 * 2 * pi))) for i in range(n)])


def swept_to(m, knot, first=58, last=302, number=17, z=1.575, wide=0.07, lift=0.034, crown=False, rim=None):
    """Hair combed over the scalp from the hairline to a tie."""
    c = Vector((0, 0.07, 1.7))
    k = (Vector(knot) - c).normalized()
    for j in range(number):
        a = mix(first, last, j / (number - 1))
        t = turn(radians(a))
        e = rim(a) if rim else mix(1.7, z, smooth((degrees(t) - 60) / 60))
        s0 = skin_at(radians(a), e)
        d = (s0 - c).normalized()
        pts = []
        for i in range(12):
            f = i / 11
            g = d.slerp(k, f) if d.angle(k) < 3.1 else d
            pts.append(scalp(g, lift * mix(0.2, 1, smooth((g.y + 0.1) / 0.5)) * (0.3 + 0.7 * sin(pi * min(f * 1.1, 1) * 0.5)) - 0.018 * max(1 - f * 8, 0)))
        tress(m, pts, wide, 0.34, grow=0.2, point=3.2, seed=j, out=lambda p: p - c, full=0.75, blunt=0.35, v=(0.05, 0.95))
    if crown:
        for j in range(9):
            a = mix(-74, 74, j / 8)
            d = Vector((sin(radians(a)) * 0.8, -0.1 + 0.12 * (1 - abs(a) / 74) * -1, 0.86)).normalized()
            if d.angle(k) < 0.15:
                continue
            tress(m, [scalp(d.slerp(k, i / 11), lift * 1.2) for i in range(12)], wide * 0.95, 0.34, grow=0.15, point=3.2, seed=40 + j, out=lambda p: p - c, full=0.8, blunt=0.35, v=(0.85, 0.05))


def band(m, at_, along_, r=0.03):
    ring(m, at_, r, r, 0.01, H, "band", facing(along_), 14)


def tails(sign):
    return [l for l in group("F", "tail") if l["root"][0] * sign > 0]


def tail_at(m, at_, yaw, sign=1, size=1.0, **more):
    ls = tails(sign)
    c = np.mean([l["root"] for l in ls], 0)
    for l in ls:
        turned(l, at_, yaw, size, c)
        l["tip"] = l["p"][l["uv"][:, 1].argmin()]
    for l in ls:
        put(m, [extend(l, **more)] if more else [l])


def fringe_m(m, k=0.8):
    put(m, [lift_front(l, k) for l in group("M", "fringe")])


def fringe_f(m, k=0.93, sides=1.0, **more):
    put(m, [lift_front(l, k) for l in group("F", "fringe")])
    put(m, [extend(lift_front(l, sides), **more) for l in group("F", "side")])


def back_m(m, **more):
    put(m, [extend(l, **more) for l in group("M", "back")])


def side_m(m, k=1.0, **more):
    put(m, [extend(lift_front(l, k), **more) for l in group("M", "side")])


def back_f(m):
    put(m, group("F", "gather"))


def plaited(m, path, wide, links=9, seed=0):
    P = curve(path, links * 2)
    n = links * 2
    for i in range(n):
        p = P[i]
        al = (P[i + 1] - P[i]).normalized()
        o = Vector((p.x * 0.6, p.y - 0.05, 0)).normalized()
        s_ = al.cross(o).normalized()
        f = i / n
        w = wide * mix(1, 0.62, f)
        sg = 1 if i % 2 else -1
        c = p + s_ * sg * w * 0.24
        ax = (al * 0.8 - s_ * sg * 0.62).normalized()
        up = (o - ax * o.dot(ax)).normalized()
        q = Matrix((ax.cross(up), up, ax)).transposed() if False else Matrix([[ax.cross(up)[r], up[r], ax[r]] for r in range(3)])
        b = Mesh()
        b.ball(c, (w * 0.36, w * 0.33, w * 0.62), H, "hair", q, sides=12, rows=8)
        u0 = random.Random(seed + i).random()
        m.add(b.verts, b.faces, fall, "hair", 1.0, 0.0042, uv=[(u0 + k % 12 / 12 * 0.5, 0.8 - 0.5 * (k // 12) / 8) for k in range(len(b.verts))])
    e = P[-1]
    d = (P[-1] - P[-2]).normalized()
    band(m, e, d, wide * 0.26)
    for j in range(6):
        a = j / 6 * 2 * pi
        r = Vector((cos(a), sin(a), 0)) * wide
        tress(m, [e + d * (0.1 * i / 6) + r * (0.42 * sin(pi * i / 6 * 0.8)) for i in range(7)], wide * 0.55, 0.5, seed=seed + j, out=lambda p, r=r: r, v=(0.5, 0))


# ---- the styles
@part("hair.swept")
def hair_swept(m):
    fringe_m(m, 0.8)
    side_m(m)
    back_m(m)
    put(m, group("M", "nape") + group("M", "ahoge"))


def undercap(m, back=1.56, front=1.8, lift=0.006, crown_=0.024):
    """Hair lying on the scalp, so nothing shows between the locks."""
    hs = []
    n = 80
    for j in range(9):
        r = []
        for a in around(n):
            t = degrees(turn(a))
            z0 = mix(front, back + 0.003 * sin(t * 1.9) - 0.026 * smooth((t - 128) / 50) + 0.03 * smooth((104 - t) / 14), smooth((t - (46 if front > 1.803 else 66)) / (46 if front > 1.803 else 26)))
            z = mix(z0, 1.9355, (j / 8) ** 0.8)
            # Fuller toward the crown, so the back carries on from the top of the fringe.
            puff = lift + (crown_ if front < 1.803 else 0) * smooth((z - 1.72) / 0.14) * smooth((skin_at(a, z).y - 0.045) / 0.07)
            q = skin_at(a, z, puff)
            q.z += puff * smooth((z - 1.80) / 0.12)
            r.append(q)
        hs.append((r, H))
    b = Mesh()
    b.loft(hs, "hair", ends=(False, True))
    m.add(b.verts, b.faces, H, "hair", 0.8, 0, uv=[(i % n / n * 4, mix(0.62, 0.95, i // n / 8)) for i in range(len(b.verts))])


def sheet_of(m, z, number, puff, wide, first=70, last=290, jag=0.018, seed=0, ripple=0.0, turns=2.0, shade=0, point=1.5, thick=0.34, **more):
    """A row of wide locks falling from the crown to height `z`; `ripple` waves them."""
    rnd = random.Random(seed)
    for j in range(number):
        a = mix(first, last, (j + 0.5) / number) + rnd.uniform(-2.5, 2.5)
        zz = z + rnd.uniform(-jag, jag)
        path = over(a, zz, puff + rnd.uniform(-0.004, 0.004), count=17, **more)
        n = len(path) - 1
        ph = rnd.uniform(-0.9, 0.9)
        q = []
        for i, p in enumerate(path):
            f = i / n
            e = smooth((f - 0.32) / 0.4) * ripple
            o = Vector((p.x, p.y - 0.06, 0))
            o = o.normalized() if o.length > 0.0001 else Vector((0, 1, 0))
            s_ = Vector((-o.y, o.x, 0))
            p = p + s_ * (e * sin(ph + f * turns * 2 * pi)) + o * (e * 0.55 * cos(ph + f * turns * 2 * pi))
            if p.z < 1.47 and p.y > 0.02:
                p.y = max(p.y, mix(p.y, 0.186, smooth((1.47 - p.z) / 0.12) * smooth((p.y - 0.09) / 0.06)))
            q.append(p)
        tress(m, q, wide * rnd.uniform(0.88, 1.12), thick, grow=0.42, point=point, seed=seed + j)


def parted_back(m, knots):
    """Combed from a parting down the back of the head to a tie on each side."""
    c = Vector((0, 0.07, 1.7))
    for g, k in zip((1, -1), knots):
        kd = (k - c).normalized()
        for j in range(11):
            e = mix(100, 218, j / 10)
            d = Vector((g * 0.02, -cos(radians(e - 90)) * 0 + sin(radians(e - 90)), cos(radians(e - 90)))).normalized()
            tress(m, [scalp(d.slerp(kd, i / 11), 0.040 * (0.4 + 0.6 * sin(pi * min(i / 11 * 1.1, 1) * 0.5))) for i in range(12)], 0.074, 0.34, grow=0.2, point=3.2, seed=j, out=lambda p: p - c, full=0.8, blunt=0.4, v=(0.85, 0.05))
        for j in range(5):
            s0 = skin_at(radians(g * mix(66, 96, j / 4)), mix(1.86, 1.6, j / 4))
            d = (s0 - c).normalized()
            tress(m, [scalp(d.slerp(kd, i / 9), 0.036) for i in range(10)], 0.066, 0.34, grow=0.2, point=3.2, seed=20 + j, out=lambda p: p - c, full=0.8, blunt=0.4, v=(0.7, 0.05))


def flipped(ls):
    for l in ls:
        l["p"][:, 0] *= -1
        l["f"] = [q[::-1] for q in l["f"]]
        l["tip"] = l["tip"] * [-1, 1, 1]
        l["root"] = l["root"] * [-1, 1, 1]
    return ls


@part("hair.bob")
def hair_bob(m):
    undercap(m)
    fringe_f(m, 0.93)
    sheet_of(m, 1.49, 13, 0.022, 0.118, 76, 284, 0.006, seed=1, tuck=0.22, point=3.0)
    sheet_of(m, 1.478, 14, 0.044, 0.112, 66, 294, 0.01, seed=2, tuck=0.22, point=2.8)


@part("hair.layers")
def hair_layers(m):
    undercap(m)
    sheet_of(m, 1.4, 12, 0.026, 0.1, 84, 276, 0.03, seed=3, kick=0.02, point=1.6)
    fringe_m(m, 0.8)
    side_m(m, drop=0.03, flare=0.02)
    sheet_of(m, 1.5, 12, 0.046, 0.105, 82, 278, 0.03, seed=4, kick=0.036, curl=7, point=1.6)
    back_m(m)
    put(m, group("M", "ahoge"))


@part("hair.long")
def hair_long(m):
    undercap(m)
    fringe_f(m, 0.93, drop=0.05)
    sheet_of(m, 1.19, 13, 0.024, 0.112, 74, 286, 0.02, seed=5, ripple=0.006, turns=1.2, point=2.2)
    sheet_of(m, 1.24, 14, 0.042, 0.108, 68, 292, 0.03, seed=6, ripple=0.008, turns=1.2, point=2.0)


@part("hair.ponytail")
def hair_ponytail(m):
    k = scalp((0, 0.82, 0.62), 0.03)
    undercap(m)
    fringe_f(m, 0.93)
    swept_to(m, k, number=21)
    band(m, k, (0, 0.8, 0.6), 0.034)
    tail_at(m, k, 90, size=1.05)


@part("hair.bun")
def hair_bun(m):
    k = scalp((0, 0.34, 0.94), 0.012)
    undercap(m)
    fringe_f(m, 0.93)
    swept_to(m, k, number=23)
    c = k + Vector((0, 0.012, 0.052))
    for i, (d, z_) in enumerate((((-0.062, 0.01, -0.014), (0.054, 0.054, 0.046)), ((0.062, 0.01, -0.014), (0.054, 0.054, 0.046)), ((0, 0.056, -0.012), (0.058, 0.048, 0.046)), ((0, -0.01, 0.012), (0.06, 0.058, 0.054)))):
        swirl(m, c + Vector(d), z_, Matrix.Rotation(0.5 * (i - 1.5), 3, "Y"), seed=i)


@part("hair.pigtails")
def hair_pigtails(m):
    undercap(m)
    fringe_f(m, 0.93)
    back_f(m)
    put(m, group("F", "tail"))
    for sg in (1, -1):
        c = np.mean([l["root"] for l in tails(sg)], 0)
        band(m, Vector(c) + Vector((sg * 0.012, 0, -0.004)), (sg, 0.0, -0.2), 0.034)


@part("hair.sidebraid")
def hair_sidebraid(m):
    k = scalp((0.8, 0.52, -0.5), 0.026)
    undercap(m)
    fringe_f(m, 0.93)
    c = Vector((0, 0.07, 1.7))
    kd = (k - c).normalized()
    ka, ke = (degrees(atan2(kd.x, -kd.y)), degrees(asin(kd.z)))
    way = lambda az, el: Vector((sin(radians(az)) * cos(radians(el)), -cos(radians(az)) * cos(radians(el)), sin(radians(el))))
    for j in range(13):
        e = mix(-30, 80, j / 12)
        st = mix(-74, -64, j / 12) if j < 11 else -40
        tress(m, [scalp(way(mix(st, ka - 360, f), mix(e, ke, f ** 1.7)), 0.040 * (0.3 + 0.7 * sin(pi * min(f * 1.1, 1) * 0.5))) for f in [i / 14 for i in range(15)]], 0.078, 0.34, grow=0.2, point=3.2, seed=j, out=lambda p: p - c, full=0.8, blunt=0.45, v=(0.05, 0.95))
    for j in range(7):
        az = mix(62, 78, j / 6)
        e = mix(-4, 84, j / 6)
        tress(m, [scalp(way(mix(az, ka, f), mix(e, ke, f)), 0.042 * (0.3 + 0.7 * sin(pi * min(f * 1.1, 1) * 0.5))) for f in [i / 11 for i in range(12)]], 0.072, 0.34, grow=0.2, point=3.2, seed=30 + j, out=lambda p: p - c, full=0.8, blunt=0.45, v=(0.05, 0.95))
    for j in range(9):
        d = way(mix(-50, 60, j / 8), mix(80, 70, j / 8))
        via = way(mix(196, 150, j / 8), mix(52, 30, j / 8))
        tress(m, [scalp((d * (1 - f) ** 2 + via * 2 * f * (1 - f) + kd * f * f).normalized(), 0.050 * (0.3 + 0.7 * sin(pi * min(f * 1.1, 1) * 0.5))) for f in [i / 13 for i in range(14)]], 0.082, 0.34, grow=0.2, point=3.2, seed=50 + j, out=lambda p: p - c, full=0.8, blunt=0.4, v=(0.85, 0.05))
    plaited(m, [k, (0.236, 0.1, 1.5), (0.215, -0.01, 1.42), (0.18, -0.075, 1.33), (0.165, -0.1, 1.22)], 0.092, 7)


@part("hair.halfup")
def hair_halfup(m):
    k = scalp((0, 0.9, 0.42), 0.050)
    undercap(m)
    fringe_f(m, 0.93, drop=0.03)
    sheet_of(m, 1.3, 12, 0.022, 0.112, 74, 286, 0.02, seed=7, ripple=0.006, turns=1.2, point=2.0)
    sheet_of(m, 1.34, 13, 0.036, 0.108, 70, 290, 0.03, seed=8, ripple=0.008, turns=1.2, point=2.0)
    swept_to(m, k, rim=lambda a: 1.74, lift=0.052, wide=0.075, number=15)
    c = Vector((0, 0.07, 1.7))
    for j in range(9):
        a = mix(-80, 80, j / 8)
        d = Vector((sin(radians(a)), -0.05, cos(radians(a)) * 0.9)).normalized()
        kd = (k - c).normalized()
        tress(m, [scalp(d.slerp(kd, i / 11), 0.052 * (0.35 + 0.65 * smooth(i / 5))) for i in range(12)], 0.075, 0.34, grow=0.15, point=3.2, seed=60 + j, out=lambda p: p - c, full=0.35, blunt=0.35, v=(0.85, 0.05))
    for sg in (1, -1):
        m.ball(k + Vector((sg * 0.04, 0.012, 0.004)), (0.04, 0.016, 0.026), H, "band", Matrix.Rotation(sg * -0.35, 3, "Y"))
    m.ball(k + Vector((0, 0.018, 0)), (0.014, 0.016, 0.016), H, "band")


@part("hair.wavy")
def hair_wavy(m):
    undercap(m)
    sheet_of(m, 1.4, 12, 0.028, 0.115, 76, 284, 0.02, seed=9, ripple=0.02, turns=2.1, kick=0.02, point=2.0)
    fringe_m(m, 0.82)
    side_m(m, wave=0.01, drop=0.03)
    sheet_of(m, 1.44, 13, 0.054, 0.112, 62, 298, 0.03, seed=10, ripple=0.024, turns=2.2, kick=0.02, point=2.0, thick=0.5)
    sheet_of(m, 1.6, 9, 0.066, 0.11, 70, 290, 0.03, seed=12, ripple=0.018, turns=1.7, kick=0.03, point=1.8, thick=0.5)


def curls(m, tiers, front=1.7, seed=5, wide=0.098, turns=1.55, size=0.03):
    rnd = random.Random(seed)
    for tier, (zl, pf, num) in enumerate(tiers):
        for j in range(num):
            a = 360 * (j + 0.5 * (tier % 2)) / num + rnd.uniform(-5, 5)
            t = degrees(turn(radians(a)))
            z = zl + rnd.uniform(-0.015, 0.015)
            near = t < 60
            if near:
                z = max(z, front - 0.012 + 0.055 * rnd.random())
            path = over(a, z, pf, kick=0.012, count=19)
            n = len(path) - 1
            r = size * rnd.uniform(0.85, 1.2)
            ph = rnd.choice((0, pi)) + rnd.uniform(-0.5, 0.5)
            q = []
            for i, p in enumerate(path):
                f = i / n
                e = smooth((f - 0.35) / 0.5)
                o = Vector((p.x, p.y - 0.06, (p.z - 1.68) * 0.8)).normalized()
                s_ = Vector((0, 0, 1)).cross(o).normalized()
                w = ph + f ** 1.5 * turns * 2 * pi
                q.append(p + s_ * (r * e * sin(w)) + o * (r * 0.9 * e * cos(w)))
            tress(m, q, wide * (0.8 if near else 1), 0.66, seed=tier * 50 + j, grow=0.45, point=1.9 if near else 3.0)


@part("hair.curly")
def hair_curly(m):
    undercap(m, 1.55)
    curls(m, ((1.505, 0.018, 12), (1.56, 0.046, 14), (1.64, 0.066, 14), (1.74, 0.078, 12), (1.85, 0.082, 8)))


# ---- more styles
@part("hair.short")
def hair_short(m):
    undercap(m)
    put(m, flipped([lift_front(l, 0.74) for l in group("M", "fringe")]))
    put(m, flipped(group("M", "side") + group("M", "back") + group("M", "nape")))


@part("hair.sidepart")
def hair_sidepart(m):
    undercap(m)
    side_m(m, 0.94)
    back_m(m)
    put(m, group("M", "nape"))
    for j, (a, z, kc) in enumerate(((-58, 1.66, 0.02), (-44, 1.7, 0.03), (-28, 1.735, 0.035), (-12, 1.76, 0.04), (4, 1.785, 0.045), (56, 1.67, 0.02), (44, 1.7, 0.03), (34, 1.735, 0.03))):
        tress(m, over(a, z, 0.044, pole=(26, 66), kick=kc, curl=-14 if j < 5 else 10, count=16), 0.1, 0.4, grow=0.4, point=2.0, seed=j)


@part("hair.spiky")
def hair_spiky(m):
    undercap(m)
    put(m, group("M", "nape"))
    side_m(m, 0.96)
    fringe_m(m, 0.74)
    for t, (z, p, n, k) in enumerate(((1.6, 0.022, 13, 0.026), (1.68, 0.036, 13, 0.04), (1.77, 0.046, 12, 0.055), (1.87, 0.052, 8, 0.06))):
        sheet_of(m, z, n, p, 0.116, 64 if t < 3 else 0, 296 if t < 3 else 360, 0.02, seed=20 + t, kick=k, point=1.25, thick=0.5)


@part("hair.bowl")
def hair_bowl(m):
    undercap(m)
    fringe_f(m, 0.9, sides=0.8)
    sheet_of(m, 1.59, 14, 0.04, 0.116, 62, 298, 0.004, seed=30, tuck=0.1, point=4.0)
    put(m, group("M", "nape"))


@part("hair.curtain")
def hair_curtain(m):
    undercap(m)
    side_m(m)
    back_m(m)
    put(m, group("M", "nape"))
    for g in (1, -1):
        for j, (a, z, c_) in enumerate(((60, 1.6, 8), (48, 1.625, 14), (36, 1.665, 20), (24, 1.72, 26))):
            tress(m, over(g * a, z, 0.046 + 0.004 * j, pole=(g * 5, 70), kick=0.026, curl=g * c_, count=16), 0.092, 0.42, grow=0.4, point=2.0, seed=j + g)


@part("hair.wolf")
def hair_wolf(m):
    undercap(m)
    sheet_of(m, 1.385, 11, 0.018, 0.082, 100, 260, 0.03, seed=40, kick=0.03, point=1.3)
    fringe_m(m, 0.84)
    side_m(m, drop=0.04, flare=0.03)
    back_m(m, drop=0.04, flare=0.025)
    sheet_of(m, 1.76, 11, 0.05, 0.085, 60, 300, 0.03, seed=41, kick=0.05, point=1.3)
    put(m, group("M", "ahoge"))


@part("hair.pixie")
def hair_pixie(m):
    undercap(m)
    fringe_f(m, 0.86, sides=0.72)
    side_m(m, 0.95)
    back_m(m)
    put(m, group("M", "nape"))


@part("hair.girlbob")
def hair_girlbob(m):
    undercap(m)
    fringe_f(m, 0.9)
    sheet_of(m, 1.455, 13, 0.024, 0.112, 76, 284, 0.012, seed=50, kick=0.03, point=2.4)
    sheet_of(m, 1.462, 14, 0.046, 0.108, 66, 294, 0.016, seed=51, kick=0.036, point=2.2)


@part("hair.wavybob")
def hair_wavybob(m):
    undercap(m)
    fringe_f(m, 0.92)
    sheet_of(m, 1.48, 12, 0.028, 0.112, 76, 284, 0.015, seed=52, ripple=0.018, turns=2, point=2.4, thick=0.5)
    sheet_of(m, 1.5, 13, 0.05, 0.108, 66, 294, 0.02, seed=53, ripple=0.022, turns=2, kick=0.015, point=2.4, thick=0.5)


@part("hair.hime")
def hair_hime(m):
    undercap(m)
    fringe_f(m, 0.88, sides=0.78)
    sheet_of(m, 1.18, 13, 0.024, 0.112, 78, 282, 0.006, seed=54, point=4.5)
    sheet_of(m, 1.19, 14, 0.042, 0.108, 74, 286, 0.006, seed=55, point=4.5)
    for g in (1, -1):
        for j in range(3):
            tress(m, over(g * (60 + j * 9), 1.48, 0.036, count=15), 0.066, 0.34, grow=0.4, point=7, seed=56 + j, blunt=0.5)


@part("hair.braids")
def hair_braids(m):
    undercap(m)
    fringe_f(m, 0.93)
    knots = [scalp((g * 0.9, 0.36, -0.36), 0.026) for g in (1, -1)]
    parted_back(m, knots)
    for g, k in zip((1, -1), knots):
        plaited(m, [k, (g * 0.24, 0.075, 1.5), (g * 0.222, -0.01, 1.41), (g * 0.19, -0.07, 1.31), (g * 0.178, -0.09, 1.21)], 0.088, 7, seed=g + 1)


@part("hair.hightail")
def hair_hightail(m):
    k = scalp((0, 0.45, 0.9), 0.03)
    undercap(m)
    fringe_f(m, 0.93)
    swept_to(m, k, number=21)
    band(m, k, (0, 0.4, 0.9), 0.036)
    tail_at(m, k + Vector((0, 0.01, 0.03)), 90, size=1.12)


@part("hair.lowbun")
def hair_lowbun(m):
    k = scalp((0, 0.92, -0.34), 0.012)
    undercap(m)
    fringe_f(m, 0.93, drop=0.02)
    swept_to(m, k, number=19)
    c = k + Vector((0, 0.036, -0.006))
    swirl(m, c, (0.08, 0.056, 0.066), seed=2)
    swirl(m, c + Vector((0, 0.022, 0.004)), (0.05, 0.046, 0.042), Matrix.Rotation(0.8, 3, "Y"), seed=3)
    for j in range(9):
        a = mix(-70, 70, j / 8)
        d = Vector((sin(radians(a)), 0.05, cos(radians(a)))).normalized()
        tress(m, [scalp(d.slerp((k - Vector((0, 0.07, 1.7))).normalized(), i / 11), 0.034 * (0.3 + 0.7 * smooth(i / 5))) for i in range(12)], 0.076, 0.34, point=3.2, seed=60 + j, out=lambda p: p - Vector((0, 0.07, 1.7)), full=0.4, blunt=0.35, v=(0.85, 0.05))


@part("hair.buns")
def hair_buns(m):
    undercap(m)
    fringe_f(m, 0.93)
    knots = [scalp((g * 0.64, 0.18, 0.76), 0.034) for g in (1, -1)]
    parted_back(m, knots)
    for g, k in zip((1, -1), knots):
        swirl(m, k + Vector((g * 0.012, 0, 0.012)), (0.074, 0.07, 0.066), Matrix.Rotation(g * 0.6, 3, "Y"), seed=g + 4)
        swirl(m, k + Vector((g * 0.034, -0.012, 0.04)), (0.046, 0.046, 0.042), Matrix.Rotation(-g * 0.8, 3, "Y"), seed=g + 8)


def combed(m, k, lift=0.02, low=1.6):
    """Everything drawn back off the forehead."""
    c = Vector((0, 0.07, 1.7))
    kd = (k - c).normalized()
    for j in range(17):
        a = mix(-86, 86, j / 16)
        z = mix(1.8, 1.7, smooth((abs(a) - 42) / 40))
        s0 = skin_at(radians(a), z)
        d = (s0 - c).normalized()
        via = (d + Vector((0, -0.05, 0.62))).normalized()
        pts = []
        for i in range(14):
            f = i / 13
            g = (d * (1 - f) ** 2 + via * 2 * f * (1 - f) + kd * f * f).normalized()
            pts.append(scalp(g, (lift + 0.022 * (1 - abs(a) / 86)) * sin(pi * min(f * 1.3, 1) * 0.5) - 0.022 * max(1 - f * 7, 0)))
        tress(m, pts, 0.07, 0.42, grow=0.2, point=3.0, seed=j, out=lambda p: p - c, full=0.65, blunt=0.3)


@part("hair.slick")
def hair_slick(m):
    undercap(m, front=1.806)
    combed(m, scalp((0, 0.92, 0.2)))
    sheet_of(m, 1.56, 12, 0.030, 0.08, 78, 282, 0.012, seed=61, kick=0.016, point=1.5)


@part("hair.manbun")
def hair_manbun(m):
    k = scalp((0, 0.8, 0.62), 0.02)
    undercap(m, front=1.806)
    swept_to(m, k, first=84, last=276, number=17)
    combed(m, k)
    band(m, k, (0, 0.8, 0.6), 0.032)
    swirl(m, k + Vector((0, 0.03, 0.026)), (0.056, 0.05, 0.05), seed=6)
    swirl(m, k + Vector((0, 0.044, 0.036)), (0.036, 0.034, 0.032), Matrix.Rotation(0.9, 3, "X"), seed=7)


@part("hair.quiff")
def hair_quiff(m):
    undercap(m, front=1.806)
    side_m(m, 0.9)
    back_m(m)
    put(m, group("M", "nape"))
    for j in range(11):
        a = mix(-52, 52, j / 10)
        s0 = skin_at(radians(a), 1.8, 0.004)
        b_ = Vector((sin(radians(a)) * 0.06, 0, 0))
        h = 0.105 - 0.045 * (abs(a) / 52)
        tress(m, curve([s0, s0 + Vector((0, -0.03, 0.045)) + b_ * 0.4, s0 + Vector((0.012, 0.004, 0.045 + h)) + b_, s0 + Vector((0.035, 0.085, 0.055 + h * 0.95)) + b_, Vector((s0.x * 0.8 + 0.03, 0.15, 1.95))], 14), 0.08, 0.55, grow=0.3, point=2.2, seed=j, full=0.6)


@part("hair.buzz")
def hair_buzz(m):
    undercap(m, 1.565, 1.8, 0.01, 0.0)
    undercap(m, 1.6, 1.812, 0.016, 0.0)


@part("hair.cropped")
def hair_cropped(m):
    undercap(m, crown_=0.0)
    put(m, [lift_front(l, 0.8) for l in group("M", "nape")])
    fringe_low(m)


@part("hair.tucked")
def hair_tucked(m):
    undercap(m, crown_=0.0)
    first = len(m.verts)
    fringe_f(m, 0.93)
    # Pressed flat to the skull above the brow, to go under any hat.
    for i in range(first, len(m.verts)):
        p = m.verts[i] - SKULL
        far = Vector((p.x / (SPAN.x + 0.016), p.y / (SPAN.y + 0.016), p.z / (SPAN.z + 0.016))).length
        rise = p.z / max(p.length, 1e-6)
        if far > 1:
            m.verts[i] = SKULL + p * mix(1, 1 / far, smooth((rise - 0.10) / 0.22))


def fringe_low(m):
    """A short fringe swept to one side, flat enough for any hat."""
    for t, (number, low, wide) in enumerate(((8, 1.712, 0.078), (6, 1.742, 0.070))):
        for j in range(number):
            a = mix(-58, 66, (j + 0.5 * t) / (number - 1 + t))
            z = low - 0.040 * smooth((abs(a) - 34) / 26) + 0.012 * (j % 2)
            path = [skin_at(radians(a + 20 - 34 * (i / 8) ** 1.4), mix(1.86, z, i / 8), 0.004 * t + 0.011 * sin(pi * min(i / 8 * 0.8, 1)) - 0.012 * max(1 - i / 2, 0)) for i in range(9)]
            tress(m, path, wide, 0.26, grow=0.40, point=1.7, seed=j + 10 * t, v=(0.75, 0.05))


# --- hats and things worn on the face ---------------------------------------------------------

def crown(m, paint, front, side, back, lift, tall=0.0, tone=1.0, shape=None, n=44, rings=12):
    """The bowl of a hat, `tall` above the skull; `shape(angle, f)` presses folds or ribs into it. Gives its edge and its cloth."""
    def line(a):
        a = turn(a)
        return mix(front, side, smooth(a / (pi / 2))) if a < pi / 2 else mix(side, back, smooth((a - pi / 2) / (pi / 2)))
    first = len(m.faces)
    rows = []
    for i in range(rings + 1):
        f = i / rings
        points = []
        for a in around(n):
            p = hair_at(degrees(a), mix(line(a), 88, f), lift + (shape(a, f) if shape else 0))
            p.z += tall * smooth(f * 1.4)
            points.append(p)
        rows.append((points, H))
    m.loft(rows, paint, ends=(False, True), tone=tone)
    return line, Cloth(m, first)


def over_hat(a, e, out=0.12, up=0.0):
    """A point outside a hat at bearing `a` and elevation `e`."""
    return hair_at(a, e, out) + Vector((0, 0, up))


def blossom(m, p, out, size, paint, heart="metal", petals=5, turned=0.0, tone=1.0):
    """A flower: cupped petals round a domed heart."""
    face = facing(out)
    for k in range(petals):
        a = k / petals * 2 * pi + turned
        tilt = face @ Matrix.Rotation(a, 3, "Z") @ Matrix.Rotation(radians(-16), 3, "Y")
        m.ball(p + face @ Vector((size * 0.62 * cos(a), size * 0.62 * sin(a), size * 0.16)), (size * 0.50, size * 2.05 / petals, size * 0.13), H, paint, tilt, sides=9, rows=4, ink=0.0022, tone=tone * (0.94 + 0.06 * (k % 2)))
    m.ball(p + face @ Vector((0, 0, size * 0.26)), (size * 0.30, size * 0.30, size * 0.18), H, heart, face, sides=9, rows=5, ink=0.0014)


def leaf(m, p, out, way, long, wide, paint="accent", weights=None, tone=1.0):
    """A leaf from `p` along `way`, creased down the middle."""
    way = (way - out * way.dot(out)).normalized()
    side = way.cross(out).normalized()
    rings = []
    for i in range(8):
        f = i / 7
        w = wide * max(sin(pi * f ** 0.75), 0.03)
        c = p + way * (long * f) + out * (0.010 * sin(pi * f))
        rings.append(([c + side * w + out * w * 0.35, c, c - side * w + out * w * 0.35, c - out * 0.004], weights or H))
    m.loft(rings, paint, ends=(True, True), tone=tone, ink=0.0022)


def big_bow(m, knot, size, paint, weights, turned=None, tails=1.0, tone=1.0):
    """A ribbon bow: hollow loops, a pinched knot and notched ends. It lies in the x-z plane of `turned`."""
    turned = turned or Matrix.Identity(3)
    w = lambda x, y, z: knot + turned @ (Vector((x, y, z)) * size)
    for side, _ in SIDES:
        # The loop is a band that goes out, round and back.
        for back in (0, 1):
            rings = []
            for i in range(9):
                f = i / 8
                x = 0.012 + 0.150 * f
                h = mix(0.018, 0.068, smooth(f * 1.5)) * (1 - 0.22 * smooth((f - 0.75) / 0.25))
                y = (0.030 * sin(pi * min(f * 0.92 + 0.02, 1)) ** 0.8) * (1 if back else -1)
                rise = 0.030 * sin(f * 1.7)
                row = []
                for j in range(7):
                    v = j / 6 * 2 - 1
                    row.append(w(side * x, y + 0.006 * cos(v * pi * 1.5) * (1 - f) * (-1 if not back else 1), rise + h * v))
                row += [q + turned @ Vector((0, (-0.006 if back else 0.006) * size, 0)) for q in reversed(row)]
                rings.append((row, weights))
            m.loft(rings, paint, ends=(True, True), tone=[(0.62 if back else 0.74) * tone, *[(0.70 if back else mix(0.84, 1.02, i / 7)) * tone for i in range(8)]])
        first = len(m.faces)
        if tails:
            path = curve([w(side * 0.006, 0.002, -0.010), w(side * 0.030, -0.012, -0.060 * tails), w(side * 0.064, -0.004, -0.115 * tails), w(side * 0.076, -0.010, -0.170 * tails)], 9)
            rings = []
            for i, p in enumerate(path):
                f = i / 9
                half = mix(0.014, 0.036, smooth(f * 1.2))
                out = turned @ Vector((half * size, 0, 0.004 * side * size))
                dip = turned @ Vector((0, 0, 0.026 * size)) * (f > 0.99)
                deep = turned @ Vector((0, -0.0045 * size, 0))
                fold_ = turned @ Vector((0, -0.009 * size * sin(pi * f), 0))
                rings.append(([p - out, p - out + deep, p + deep + dip + fold_, p + out + deep, p + out, p + dip + fold_], weights))
            m.loft(rings, paint, ends=(True, True), tone=[0.72 * tone, 0.80 * tone, *[0.94 * tone] * 8])
    m.box(w(0, -0.004, 0.0), (0.023 * size, 0.032 * size, 0.030 * size), weights, paint, turned, soft=0.7, tone=0.96 * tone)


@part("hat.straw")
def straw(m):
    """A wide plaited brim with a wave in it, a pinched crown, a ribbon and field flowers."""
    line, _ = crown(m, "hat", 24, 24, 24, 0.052, 0.052, shape=lambda a, f: -0.020 * smooth((f - 0.45) / 0.3) * abs(sin(a)) ** 3 - 0.012 * smooth((f - 0.75) / 0.2) * (cos(a) ** 2) + 0.0016 * cos(f * 80), rings=30,
                    tone=lambda p: 0.97 + 0.05 * cos((p.z - 1.80) * 330) + 0.03 * cos(atan2(p.x, 0.066 - p.y) * 44))
    base = hair_at(0, 24, 0.0).z
    def brim(a, f, under=0.0):
        p = hair_at(degrees(a), 24, mix(0.040, 0.215, f))
        # Down at the front and back, up at the sides, with a soft ripple at the edge.
        p.z = base + 0.030 - 0.030 * f + (0.026 * f * f) * (-cos(2 * a)) + 0.007 * f * f * sin(5 * a + 0.8) + under + 0.0014 * cos(f * 44)
        return p
    n = 72
    top, low = [i / 14 for i in range(15)], [1.0, 0.8, 0.5, 0.2, 0.0]
    plait = lambda p: 0.98 + 0.05 * cos(atan2(p.x, 0.066 - p.y) * 72)
    m.loft([*[([brim(a, f) for a in around(n)], H) for f in top], *[([brim(a, f, -0.010) for a in around(n)], H) for f in low]], "hat",
           tone=[*[(lambda p, i=i: plait(p) * (0.80 if i == 0 else 0.93 if i % 3 == 0 else 1.0)) for i in range(15)], *[0.70] * 5])
    binding(m, [brim(a, 1.0, -0.004) for a in around(n)], "hat", 0.0072, 0.84, lambda p: H, True)
    # The ribbon, folded over itself, with a bow behind one side.
    first = len(m.faces)
    m.loft([([hair_at(degrees(a), 27, 0.056 + g) + Vector((0, 0, dz + 0.012)) for a in around(48)], H)
            for dz, g in ((-0.030, 0.004), (-0.028, 0.012), (0.004, 0.008), (0.030, 0.000), (0.032, -0.012))], "band", ink=FINE)
    tape = Cloth(m, first)
    for a in range(0, 360, 60):
        crease(m, tape, [over_hat(a + b, 25.5 + 1.2 * sin(b), 0.14, 0.02) for b in (0, 30, 60)], 0.0022, "band", 0.74, 0.0014, 6, 1.0)
    spot_ = hair_at(52, 30, 0.072)
    out = (spot_ - SKULL).normalized()
    for g, long in ((50, 0.066), (150, 0.060), (-60, 0.056)):
        way = facing(out) @ Vector((cos(radians(g)), sin(radians(g)), 0))
        leaf(m, spot_, out, way, long, 0.018)
    blossom(m, spot_ + out * 0.006, out, 0.036, "white", petals=7)
    for a, e, s in ((37, 31, 0.024), (65, 27, 0.022)):
        q = hair_at(a, e, 0.074)
        blossom(m, q, q - SKULL, s, "top" if a > 50 else "accent", petals=5, turned=a)


@part("hat.cap")
def baseball(m, hemp=False):
    """Six stitched panels, the front one pale with a badge (an apple, or a hemp leaf), under a curved peak."""
    line, cloth = crown(m, "hat", 22, 13, -6, 0.040, 0.020, shape=lambda a, f: 0.006 * smooth(1 - f) * (cos(a) > 0) * cos(a) + 0.004 * abs(cos(a * 3)) * sin(pi * f))
    for a in (-32, 32, 90, 150, 210, 270):
        seam = [over_hat(a, mix(line(radians(a)) + 1, 86, i / 6), 0.10, 0.02) for i in range(7)]
        crease(m, cloth, seam, 0.0022, "hat", 0.62, 0.0014, 12, 1.0)
        for g in (-2.6, 2.6):
            stitches(m, cloth, [over_hat(a + g * (1 + 0.6 * i), mix(line(radians(a)) + 1, 74, i / 4), 0.10, 0.02) for i in range(5)], "hat", 1.35, 0.017)
        # An eyelet in each panel but the front one.
        if a == -32:
            continue
        p, out, _ = cloth.on(over_hat(a + 30, 56, 0.10, 0.02), 0.001)
        ring(m, p, 0.0058, 0.0058, 0.0024, H, "hat", facing(out), n=9, tone=0.66, ink=0)
    # The pale front with an apple badge.
    patch(m, cloth, lambda u, v: over_hat(u * mix(31, 25, (v + 1) / 2), 48 + v * 20, 0.10, 0.012), "band", 1.0, 0.0034, 12, 8, 0)
    badge, out, _ = cloth.on(over_hat(0, 44, 0.12, 0.012), 0.006)
    face = facing(out)
    if hemp:
        hemp_print(m, cloth, lambda x, y: over_hat(degrees(x / 0.24), 40 + degrees(y / 0.27), 0.12, 0.012), 0.072, "accent", lift=0.0062)
    else:
        for g in (-1, 1):
            m.ball(badge + face @ Vector((g * 0.0125, 0, 0)), (0.0205, 0.0265, 0.006), H, "hat", face, sides=12, rows=4, ink=0.0020)
        up = (face @ Vector((0, 1, 0)))
        up = up if up.z > 0 else -up
        leaf(m, badge + up * 0.022, out, up + face @ Vector((0.9, 0, 0)), 0.030, 0.009)
    # The peak: rooted along the front edge, domed across and dipped ahead.
    def peak(u, v, g):
        a = u * radians(62)
        root = hair_at(degrees(a), line(a), 0.036)
        reach = 0.158 * max(cos(a * 1.44), 0.0) ** 0.62
        return root + Vector((sin(a) * 0.012 * v, -reach * v - 0.004 * v, 0.012 + (reach / 0.158) * (0.012 * sin(pi * v) * (1 - u * u) - 0.036 * v ** 1.6 - 0.034 * u * u * v) + g))
    first = len(m.faces)
    # Closer together at the ends, where the edge turns sharply; the binding runs through the same points.
    even = lambda t: (1 - (1 - abs(t)) ** 1.9) * (1 if t > 0 else -1)
    slab(m, lambda u, v, g: peak(even(u * 2 - 1), v, g), 28, 8, "hat", H, 0.010)
    visor = Cloth(m, first)
    for f in (0.50, 0.66, 0.82):
        stitches(m, visor, [peak(u, f, 0.04) for u in (-0.86, -0.5, 0, 0.5, 0.86)], "hat", 1.35, 0.016)
    binding(m, [peak(even(i / 14 - 1), 1.0, -0.005) for i in range(29)], "band", 0.0072, 1.0, lambda p: H)
    # The strap over the opening behind, and the button on top.
    for z in (0.004,):
        binding(m, [hair_at(a, line(radians(a)) + 2, 0.041) + Vector((0, 0, z)) for a in range(146, 215, 8)], "band", 0.0085, 0.92, lambda p: H)
    top = SKULL + Vector((0, 0, SPAN.z + 0.060))
    m.ball(top, (0.019, 0.019, 0.011), H, "band", ink=FINE)


@part("hat.beanie")
def beanie(m):
    """Ribbed wool with a deep turned-up brim, a patterned band and a fat pompom."""
    n = 72
    cloth_first = len(m.faces)
    line, cloth = crown(m, "hat", 24, 10, -14, 0.040, 0.050, n=n, rings=24, shape=lambda a, f: 0.0042 * cos(a * 18) * (1 - f * f) + 0.012 * sin(pi * f),
                        tone=lambda p: 0.93 + 0.09 * cos(atan2(p.x, 0.066 - p.y) * 18))
    fold = []
    for low, grow in ((-0.030, 0.000), (-0.034, 0.014), (-0.024, 0.026), (0.004, 0.030), (0.034, 0.027), (0.046, 0.016), (0.044, 0.002)):
        fold.append(([hair_at(degrees(a), line(a), 0.038 + grow + 0.0032 * cos(k * pi) * (grow > 0.01)) + Vector((0, 0, low + 0.004)) for k, a in enumerate(around(96))], H))
    m.loft(fold, "band", tone=[0.6, 0.84, *[lambda p: 0.93 + 0.08 * cos(atan2(p.x, 0.066 - p.y) * 48)] * 4, 0.6])
    # Knitted in with a second wool, stitch by stitch.
    pattern = ("x...x...x...", "............", ".....xx.....", "....xxxx....", "x..xx..xx..x", "xxxx....xxxx", "x..xx..xx..x", "....xxxx....", ".....xx.....", "............", "x...x...x...")
    for r, row in enumerate(pattern):
        for k in range(n):
            if row[k % 12] == "x":
                m.paints[cloth_first + (r + 5) * n + k] = "band"
    # The pompom: a ball of cut ends.
    top = SKULL + Vector((0, 0.006, SPAN.z + 0.122))
    m.ball(top, 0.050, H, "band", sides=14, rows=9, tone=0.80)
    for i in range(34):
        z = 1 - 1.75 * (i + 0.5) / 34
        a = i * 2.39996
        out = Vector((cos(a) * (1 - z * z) ** 0.5, sin(a) * (1 - z * z) ** 0.5, z))
        m.tube([top + out * 0.034, top + out * 0.056, top + out * 0.070], [0.0160, 0.0155, 0.0040], H, "band", sides=6, ink=0.0026, tone=0.94 + 0.10 * (i % 2))


@part("hat.beret")
def beret(m):
    """Soft felt slouched over one ear, gathered into a leather band."""
    tilt = Matrix.Rotation(radians(-13), 3, "Y") @ Matrix.Rotation(radians(-6), 3, "X")
    base = SKULL + Vector((0.020, 0.018, 0.132))
    def felt(a, r, z):
        # It sags to the left, and is gathered in where it meets the band.
        slump = 0.5 + 0.5 * cos(a - 0.5)
        wide = smooth((r - 0.21) / 0.06)
        gather = 0.0055 * cos(a * 17) * smooth(1 - abs(z - 0.006) / 0.045)
        r = r + gather + 0.030 * slump * wide + 0.006 * wide * sin(3 * a + 1)
        return base + tilt @ Vector((r * cos(a) * 1.00, r * 0.99 * sin(a), z - 0.040 * slump * wide * (1.1 - z / 0.17) + 0.006 * wide * sin(2 * a)))
    first = len(m.faces)
    rows = ((0.222, -0.030), (0.226, -0.010), (0.244, 0.014), (0.272, 0.036), (0.292, 0.060), (0.294, 0.086), (0.274, 0.114), (0.232, 0.138), (0.170, 0.156), (0.095, 0.166), (0.020, 0.168))
    m.loft([([felt(a, r, z) for a in around(68)], H) for r, z in rows], "hat", ends=(False, True), tone=[0.62, 0.68, 0.82, 0.92, 1, 1, 1, 1, 1, 1, 1])
    cloth = Cloth(m, first)
    for a, r0, r1, lean in ((-70, 0.26, 0.15, 14), (-30, 0.27, 0.12, -10), (20, 0.27, 0.16, 12), (75, 0.26, 0.13, -14), (130, 0.27, 0.14, 12), (200, 0.27, 0.15, -12), (245, 0.26, 0.13, 10)):
        crease(m, cloth, [base + tilt @ Vector((r * cos(radians(b)), r * sin(radians(b)), 0.22)) for r, b in ((r0, a), ((r0 + r1) / 2, a + lean * 0.3), (r1, a + lean))], 0.0062, "hat", 0.80)
    first = len(m.faces)
    m.loft([([base + tilt @ Vector((r * cos(a), r * 1.02 * sin(a), z)) for a in around(48)], H)
            for r, z in ((0.214, -0.056), (0.230, -0.054), (0.236, -0.024), (0.224, -0.018))], "band", ink=FINE)
    strip = Cloth(m, first)
    for a in range(0, 360, 60):
        stitches(m, strip, [base + tilt @ Vector((0.30 * cos(radians(a + b)), 0.30 * sin(radians(a + b)), -0.030)) for b in (0, 30, 58)], "band", 1.5, 0.016, 0.0014)
    top = base + tilt @ Vector((0, 0, 0.166))
    m.tube([top - Vector((0, 0, 0.004)), top + Vector((0.004, 0, 0.022)), top + Vector((0.020, 0, 0.044))], [0.012, 0.009, 0.0085], H, "hat", sides=8, ink=FINE)
    # A little pin.
    p, out, _ = strip.on(base + tilt @ Vector((-0.14, -0.30, -0.036)), 0.004)
    blossom(m, p, out, 0.017, "metal", "white", 5)


@part("hat.bow")
def bow(m):
    """A big ribbon tied at the back of the crown; it goes with any hair."""
    knot = SKULL + Vector((0, 0.075, SPAN.z + 0.068))
    big_bow(m, knot, 1.18, "band", H, Matrix.Rotation(radians(-14), 3, "X"))


@part("hat.bucket")
def bucket(m, hemp=False):
    """Soft cotton with a flat top and a brim stitched round and round."""
    line, cloth = crown(m, "hat", 22, 22, 22, 0.048, 0.030, shape=lambda a, f: 0.020 * smooth((f - 0.25) / 0.3) * smooth((0.72 - f) / 0.22) + 0.0022 * sin(a * 5 + f * 9) * sin(pi * f))
    base = hair_at(0, 22, 0.0).z
    def brim(a, f, under=0.0):
        p = hair_at(degrees(a), 22, mix(0.040, 0.148, f))
        p.z = base + 0.014 - 0.078 * f ** 1.25 + 0.007 * f * sin(4 * a + 0.6) + 0.004 * f * sin(7 * a) + under
        return p
    first = len(m.faces)
    m.loft([([brim(a, f) for a in around(64)], H) for f in (0, 0.15, 0.3, 0.5, 0.7, 0.85, 1.0)] + [([brim(a, f, -0.011) for a in around(64)], H) for f in (1.0, 0.6, 0.2)],
           "hat", tone=[0.72, 0.9, 1, 1, 1, 1, 0.96, 0.62, 0.6, 0.55])
    round_ = Cloth(m, first)
    for f in (0.26, 0.44, 0.62, 0.80, 0.94):
        for a in range(0, 360, 60):
            stitches(m, round_, [brim(radians(a + b), f, 0.04) for b in (0, 20, 40, 59)], "hat", 0.72, 0.017, 0.0017)
    top = [over_hat(a, 61, 0.12, 0.04) for a in range(0, 360, 30)]
    for a in range(0, 360, 90):
        crease(m, cloth, [over_hat(a + b, 61, 0.12, 0.035) for b in (0, 30, 60, 90)], 0.0022, "hat", 0.64, 0.0014, 9, 1.0)
        crease(m, cloth, [over_hat(a + 45, e, 0.12, 0.03) for e in (26, 42, 60)], 0.0022, "hat", 0.64, 0.0014, 7, 1.0)
    for a in (72, 84, -72, -84):
        p, out, _ = cloth.on(over_hat(a, 48, 0.12, 0.02), 0.001)
        ring(m, p, 0.0068, 0.0068, 0.0028, H, "metal", facing(out), n=10, ink=0.0012)
    first = len(m.faces)
    m.loft([([hair_at(degrees(a), 25, 0.049 + g) + Vector((0, 0, dz + 0.004)) for a in around(48)], H)
            for dz, g in ((-0.014, 0.000), (-0.012, 0.010), (0.024, 0.008), (0.026, -0.006))], "band", ink=FINE)
    tape = Cloth(m, first)
    if hemp:
        for k, a in enumerate(range(0, 360, 45)):
            hemp_print(m, cloth, lambda x, y: over_hat(a + degrees(x / 0.24), 41 + degrees(y / 0.27), 0.12, 0.03), 0.046, "accent", spin=(-14, 12)[k % 2], vein=0)
        for k, a in enumerate(range(20, 380, 40)):
            hemp_print(m, round_, lambda x, y: brim(radians(a) + x / 0.31, 0.58 - y / 0.115, 0.04), 0.036, "accent", spin=(150, 205)[k % 2], vein=0)
        return
    p, out, _ = tape.on(over_hat(-38, 27, 0.12), 0.003)
    blossom(m, p, out, 0.028, "white", petals=6)


@part("hat.bandana")
def bandana(m):
    """A printed kerchief tied behind the neck, its corner hanging down."""
    line, cloth = crown(m, "band", 30, 12, -20, 0.032, 0.006, shape=lambda a, f: 0.0045 * sin(a * 6 + 1.5) * smooth((turn(a) - 1.2) / 1.2) * (1 - f))
    # A pale border and a print of dots and little petals.
    for a in range(0, 360, 60):
        crease(m, cloth, [over_hat(a + b, line(radians(a + b)) + 6.5, 0.10) for b in (0, 20, 40, 60)], 0.0030, "white", 1.0, 0.0018, 8, 1.0)
    for row, (e, number) in enumerate(((22, 12), (40, 9), (58, 6), (76, 3))):
        for k in range(number):
            a = (k + 0.5 * (row % 2)) * 360 / number
            e_ = e + mix(8, -20, smooth(turn(radians(a)) / pi)) * (1 - row / 3) + 8 * (1 - row / 3)
            if e_ < line(radians(a)) + 11:
                continue
            p, out, _ = cloth.on(over_hat(a, e_, 0.10), 0.0016)
            face = facing(out)
            m.ball(p, (0.0062, 0.0062, 0.0022), H, "white", face, sides=8, rows=3, ink=0)
            for q in range(4):
                b = q * pi / 2 + a
                m.ball(p + face @ Vector((0.0165 * cos(b), 0.0165 * sin(b), 0)), (0.0072, 0.0038, 0.0020), H, "white", face @ Matrix.Rotation(b, 3, "Z"), sides=7, rows=3, ink=0)
    # The rolled edge.
    edge = [hair_at(degrees(a), line(a), 0.034) for a in around(48)]
    m.tube([*edge, edge[0]], [0.0100] * 49, H, "band", sides=7, ends=(False, False), tone=0.86, ink=FINE)
    for a in (20, 70, 120, -20, -70, -120):
        crease(m, cloth, [over_hat(a * 1.10, line(radians(a)) + 12, 0.10), over_hat(a * 1.22, line(radians(a)) + 18, 0.10), over_hat(a * 1.32, line(radians(a)) + 20, 0.10)], 0.0050, "band", 0.76)
    knot = hair_at(180, -21, 0.052)
    m.ball(knot, (0.027, 0.021, 0.022), H, "band", ink=FINE)
    for side, _ in SIDES:
        path = curve([knot, knot + Vector((side * 0.040, 0.030, -0.016)), knot + Vector((side * 0.074, 0.040, -0.056)), knot + Vector((side * 0.080, 0.036, -0.100))], 7)
        m.tube(path, [(w, 0.006) for w in (0.010, 0.018, 0.025, 0.029, 0.027, 0.020, 0.011, 0.002)], H, "band", sides=8, ink=FINE, tone=0.96)
    m.tube(curve([knot, knot + Vector((0, 0.020, -0.050)), knot + Vector((0, 0.014, -0.110)), knot + Vector((0, 0.010, -0.150))], 7), [(w, 0.006) for w in (0.030, 0.046, 0.050, 0.044, 0.034, 0.022, 0.010, 0.001)], H, "band", sides=8, ink=FINE, tone=0.86)


@part("hat.flowers")
def flowers(m):
    """A crown of roses, daisies and leaves on twisted vines; it goes with any hair."""
    spot_ = lambda a, lift=0.074: hair_at(a, 36 - 9 * cos(radians(a)), lift)
    for g in (0, pi):
        vine = [spot_(a, 0.070 + 0.006 * cos(radians(a) * 14 + g)) + Vector((0, 0, 0.006 * sin(radians(a) * 14 + g))) for a in range(0, 360, 6)]
        m.tube([*vine, vine[0]], [0.0058] * 61, H, "accent", sides=5, ends=(False, False), ink=0.0022, tone=0.80)
    rnd = random.Random(4)
    for i, a in enumerate(range(0, 360, 20)):
        p = spot_(a, 0.082)
        out = (p - SKULL).normalized()
        kind = i % 4
        for g in (rnd.uniform(20, 70), rnd.uniform(-160, -110)):
            leaf(m, spot_(a + 8, 0.074), out, facing(out) @ Vector((cos(radians(g)), sin(radians(g)), 0)), rnd.uniform(0.040, 0.052), 0.013, tone=rnd.uniform(0.86, 1.1))
        if kind == 0:
            # A rose: petals wrapped round each other.
            face = facing(out)
            for ring_, (number, reach, big, up) in enumerate(((5, 0.020, 0.019, 0.000), (4, 0.012, 0.015, 0.008), (3, 0.005, 0.010, 0.014))):
                for k in range(number):
                    b = k / number * 2 * pi + ring_ * 0.6 + i
                    m.ball(p + face @ Vector((reach * cos(b), reach * sin(b), up)), (big * 0.62, big, big * 0.72), H, "band", face @ Matrix.Rotation(b, 3, "Z") @ Matrix.Rotation(0.5, 3, "Y"), sides=8, rows=5, ink=0.0020, tone=0.88 + 0.09 * ring_)
        elif kind == 2:
            blossom(m, p, out, 0.033, "white", petals=8, turned=i)
        else:
            blossom(m, p, out, 0.022, "hat" if kind == 1 else "trim", "white" if kind == 1 else "metal", petals=5, turned=i)


@part("face.earrings")
def earrings(m):
    """Gold hoops with a pearl."""
    for side, _ in SIDES:
        c = Vector((side * 0.233, 0.050, 1.528))
        hoop = [c + Vector((0, 0.019 * sin(a), 0.021 * cos(a))) for a in around(18)]
        m.tube([*hoop, hoop[0]], [0.0036] * 19, H, "metal", sides=6, ends=(False, False), ink=0.0018)
        m.ball(c + Vector((0, 0, -0.026)), 0.0092, H, "white", sides=10, rows=6, ink=0.0020)
        m.ball(c + Vector((0, -0.001, 0.021)), 0.0056, H, "metal", sides=8, rows=5, ink=0.0014)


def spectacles(m, wide=0.064, high=0.066, lens=None, paint="frame", soft=2.0, thick=0.0060, brow=0.0):
    """Frames shaped to the face, with a glint on the glass; `brow` thickens the top of the rims."""
    for side, _ in SIDES:
        middle = Vector((side * EYE[0], EYE[1] - 0.004))
        rim = []
        for a in around(36):
            x, z = middle.x + wide * bend(cos(a), soft), middle.y + high * bend(sin(a), soft)
            rim.append(on_face(max(min(x, 0.170), -0.170), z, 0) * 1)
            rim[-1].x = x
        depth = min(p.y for p in rim) - 0.016
        rim = [Vector((p.x, mix(p.y - 0.016, depth, 0.65), p.z)) for p in rim]
        verts, faces = [], []
        for k, p in enumerate(rim):
            out = Vector((cos(k / 36 * 2 * pi), 0, sin(k / 36 * 2 * pi)))
            t = thick + brow * smooth(out.z * 1.3)
            for j in range(8):
                b = j / 8 * 2 * pi
                verts.append(p + out * (t * cos(b)) + Vector((0, thick * sin(b), 0)))
                faces.append((k * 8 + j, k * 8 + (j + 1) % 8, (k + 1) % 36 * 8 + (j + 1) % 8, (k + 1) % 36 * 8 + j))
        m.add(verts, faces, H, paint, ink=0.0022)
        center = sum(rim, Vector()) / len(rim) + Vector((0, -0.004, 0))
        if lens:
            # Dark glass, paling downward.
            m.add([center, *rim], [(0, 1 + k, 1 + (k + 1) % 36) for k in range(36)], H, lens, lambda p, z=middle.y: mix(1.0, 2.6, smooth((z + 0.02 - p.z) / 0.07)), 0)
        for x, w in ((-0.034, 0.0110), (-0.014, 0.0050)) if lens else ((-0.036, 0.0055), (-0.024, 0.0025)):
            slope, tall = 0.018, high * (0.46 if lens else 0.30)
            top = high * (0.10 if lens else 0.46)
            streak = [center + Vector((x + dx, -0.004, dz)) for dx, dz in ((slope, top + tall), (slope + w, top + tall), (w, top), (0, top))]
            m.add(streak, [(0, 1, 2, 3)], H, "glint", 1.0, 0)
        hinge = max(rim, key=lambda p: p.x * side)
        m.box(hinge + Vector((side * 0.002, 0.002, 0)), (0.0065, 0.008, 0.010), H, "metal", ink=0.0016)
        m.tube(curve([hinge, Vector((side * 0.216, -0.040, 1.654)), Vector((side * 0.236, 0.050, 1.664)), Vector((side * 0.238, 0.082, 1.640))], 8), [0.0052] * 9, H, paint, sides=8, ink=0.0022)
    y = on_face(0, 1.656, 0.018).y
    m.tube(curve([(-0.034, y + 0.004, 1.654), (0, y - 0.005, 1.666), (0.034, y + 0.004, 1.654)], 6), [0.0050] * 7, H, paint, sides=8, ink=0.0022)


@part("face.glasses")
def glasses(m):
    spectacles(m, 0.066, 0.068, thick=0.0052)


@part("face.readers")
def readers(m):
    """Squarer, in a heavy dark frame with a strong brow."""
    spectacles(m, 0.064, 0.050, None, "liner", 3.4, 0.0062, 0.0045)


@part("face.shades")
def shades(m):
    spectacles(m, 0.066, 0.052, "pupil", "liner", 2.6, 0.0060, 0.0035)


# --- beards and moustaches --------------------------------------------------------------------
#
# Each is one clean form, combed: thin where it leaves the skin, its lower edge drawn to a few broad points,
# with a shallow groove and a line of ink between them. They are parts of their own, to be mixed.

WHISKERS = ("beard", "longbeard", "shortbeard", "braidbeard", "forkbeard", "chops", "goatee", "vandyke",
            "moustache", "handlebar", "walrus", "chevron", "pencil", "horseshoe")


def beard_weights(point):
    """What reaches the chest rests partly on it, so a bowed head does not push it through the shirt."""
    low = 0.6 * smooth((1.42 - point.z) / 0.18)
    return {"Head": 1 - low, "Spine2": low}


def beard_form(top, low, puff=0.024, taper=0.72, lean=0.0, split=0.0):
    """The outer skin of a beard as `at(a, f, lift)`: `a` is the bearing in radians, `f` runs from its upper
    edge `top(a)` to its lower edge `low(a)`. Below the jaw it narrows by `taper`; `split` parts it in two."""
    deepest = min(low(radians(a)) for a in range(-80, 81, 8))

    def at_(a, f, lift=0.0):
        z = mix(top(a), low(a), f)
        full = puff * sin(pi * min(max(f, 0) * 0.62 + 0.06, 1)) ** 0.8
        p = skin_at(a, min(max(z, 1.496), 1.90), full + lift)
        hang = min(max((1.496 - z) / max(1.496 - deepest, 0.03), 0), 1.15)
        p.x *= mix(1, taper, smooth(hang) if hang < 1 else 1)
        if split:
            p.x += split * smooth(hang * 1.2) * (1 if a >= 0 else -1) * smooth(abs(a) / 0.10 + 0.25)
        p.y += lean * hang + 0.022 * hang * hang
        p.z = z
        return p
    return at_


def whisker(m, path, wide, seed=0, thick=0.15, v=(0.64, 0.08), tip=1.35, root=0.40, ink=0.0042, middle=(0, 0.05, 1.54)):
    """One lock of a beard, flat and ridged and drawn to a point."""
    c = Vector(middle)
    tress(m, path, wide, thick, grow=0.34, point=tip, seed=seed, full=root, ink=ink, weights=beard_weights, v=v,
          out=lambda p: Vector((p.x - c.x, p.y - c.y, min(p.z - c.z, 0) * 0.35)))


def brushed(m, surface, place, thick, locks=1, tooth=0.0, relief=0.003, lines=(), rows=12, back=None, seed=0, columns=6, line=0.0034, sheen=(0.62, 0.12), weights=None):
    """One form of hair on `surface(a, b, lift)`. `place(s, f)` gives its (a, b) for `s` from side to side (-1 to 1) and
    `f` from its upper to its lower edge; `thick(s, f)` how far it stands out. The lower edge has `locks` points, `tooth`
    deep. `lines` are strands drawn on it, each a list of (s, f). `back` is how deep a hanging form is behind."""
    rnd = random.Random(seed)
    long = [1 + 0.35 * (-1) ** k * rnd.uniform(0.4, 1) for k in range(locks)]
    long = [(a + b) / 2 for a, b in zip(long, reversed(long))]
    count = locks * columns

    def edge(s):
        k = min(int((s + 1) / 2 * locks), locks - 1)
        t = 1 - abs(2 * ((s + 1) / 2 * locks - k) - 1)
        return 1 + tooth * (long[k] * t ** 0.85 - 0.5)

    def ridge(s):
        t = (s + 1) / 2 * locks % 1
        return relief * ((4 * t * (1 - t)) ** 0.6 - 0.6)

    def at_(s, f, over=0.0):
        a, b = place(s, f * edge(s))
        return surface(a, b, thick(s, f) + (ridge(s) * smooth(f * 2.5) if tooth else 0) + over)
    across = [c / count * 2 - 1 for c in range(count + 1)]
    shape = Mesh()
    levels = [i / rows for i in range(rows + 1)]
    grid = [([at_(s, f) for s in across], H) for f in levels]
    if back:
        grid += [([at_(s * 0.97, f, -back * smooth(f * 2.5) - 0.004) for s in across], H) for f in (0.94, 0.6, 0.3, 0.0)]
    shape.loft(grid, "hair", closed=False)
    wide = count + 1
    m.add(shape.verts, shape.faces, weights or beard_weights, "hair", 0.98, 0.0034,
          uv=[(0.2 + i % wide / count * 1.3, mix(*sheen, min(i // wide / rows, 1))) for i in range(len(shape.verts))])

    def strand(path, w):
        """A fine line lying on the form, thin at both ends."""
        path = [Vector((p[0], p[1], 0)) for p in path]
        path = [curve(path, 10)[i] for i in range(11)] if len(path) > 2 else [path[0].lerp(path[1], i / 10) for i in range(11)]
        points = [at_(p.x, p.y, 0.0012) for p in path]
        vs = []
        for i, p in enumerate(points):
            along = points[min(i + 1, 10)] - points[max(i - 1, 0)]
            q = path[i]
            out = at_(q.x, q.y, 0.02) - at_(q.x, q.y, 0)
            side = along.cross(out).normalized() * (w / 2 * max(sin(pi * (0.12 + 0.88 * i / 10)) ** 0.7, 0.08))
            vs += [p - side, p + side]
        fs = []
        for i in range(10):
            fs.append((2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2))
        a, b, c = vs[8], vs[9], vs[11]
        q = path[4]
        if (b - a).cross(c - a).dot(at_(q.x, q.y, 0.02) - at_(q.x, q.y, 0)) < 0:
            fs = [tuple(reversed(f)) for f in fs]
        m.add(vs, fs, weights or beard_weights, "ink", 1.0, 0)
    if surface is lip_skin:
        # So thin an edge has no outline of its own on the skin: draw one round it.
        rim = [place(q, 0) for q in across] + [place(1, f * edge(1)) for f in levels[1:-1]] + [place(q, edge(q)) for q in reversed(across)] + [place(-1, f * edge(-1)) for f in reversed(levels[1:-1])]
        rim = [Vector(p) for i, p in enumerate(rim) if (Vector(p) - Vector(rim[i - 1])).length > 1e-5]
        n, vs = len(rim), []
        for i, p in enumerate(rim):
            along = (rim[(i + 1) % n] - p).normalized() + (p - rim[i - 1]).normalized()
            along = along.normalized() if along.length > 0.2 else (p - rim[i - 1]).normalized()
            wide_ = p + Vector((along.y, -along.x)) * -0.0034
            vs += [surface(p.x, p.y, 0.0014), surface(wide_.x, wide_.y, 0.0014)]
        m.add(vs, [(2 * i, 2 * i + 1, 2 * ((i + 1) % n) + 1, 2 * ((i + 1) % n)) for i in range(n)], weights or beard_weights, "ink", 1.0, 0)
    if tooth:
        # A line runs up from each notch between two points.
        for k in range(1, locks):
            if surface is lip_skin and 2 * k == locks:
                continue  # The parting: a line there would run over the lips.
            strand([(k / locks * 2 - 1, mix(0.36, 0.60, rnd.random())), (k / locks * 2 - 1, 0.985)], line)
    for path in lines:
        strand(path, line * 0.75)


def mane(m, reach, top, low, puff, taper, locks, tooth, close=0.80, seed=0, lean=0.0, split=0.0, back=0.022, lines=(), rows=12):
    """A beard from bearing -`reach` to `reach`, swept in toward the chin by `close`."""
    at_ = beard_form(top, low, 0.0, taper, lean, split)

    def thick(s, f):
        # Nothing at the upper edge and by the ears, full over the jaw, thinner again at the tips.
        return puff * smooth(f / 0.42) ** 0.7 * (1 - 0.35 * smooth((f - 0.6) / 0.4)) * mix(1, 0.12, smooth((abs(s) - 0.62) / 0.38)) + 0.0015
    rnd = random.Random(seed + 50)
    if not lines and locks > 3:
        # Strands down the middle of the points, by turns high and low.
        lines = []
        for k in range(1, locks - 1):
            s, f = (k + 0.5) / locks * 2 - 1, rnd.uniform(0.20, 0.34) if k % 2 else rnd.uniform(0.46, 0.56)
            lines.append([(s * 1.04, f), (s, f + 0.16), (s * 0.97, f + rnd.uniform(0.28, 0.38))])
    brushed(m, at_, lambda s, f: (s * reach * mix(1, close, smooth(min(f, 1))), f), thick, locks, tooth, 0.0055, lines, rows, back, seed)


def cheek_line(middle=1.499, ears=1.648, start=0.62):
    """The upper edge of a beard: under the lip, past the corners of the mouth, and up to the ears."""
    def top(a):
        t = turn(a)
        # One easy curve: a step here would fold the locks that lie across it.
        return middle + 0.022 * smooth((t - 0.10) / 0.50) + (ears - middle - 0.022) * smooth((t - start + 0.14) / 0.94)
    return top


def lower_line(chin, ears=1.545, sharp=1.0):
    """The lower edge: `chin` in the middle, up to the ears; `sharp` above 1 draws it to a point."""
    return lambda a: mix(chin, ears, smooth(turn(a) / 1.42) ** (1 / sharp) if sharp > 1 else smooth(turn(a) / 1.42))


@part("face.beard")
def beard(m):
    """Full and round, combed down from the ears and in under the chin."""
    mane(m, radians(84), cheek_line(), lower_line(1.378), 0.034, 0.74, 9, 0.26, seed=1)


@part("face.longbeard")
def longbeard(m):
    """A wise old beard to the middle of the chest, drawn to a point."""
    mane(m, radians(84), cheek_line(), lower_line(1.235, 1.550, 1.5), 0.036, 0.40, 9, 0.20, 0.72, 2, -0.012, rows=16)


@part("face.shortbeard")
def shortbeard(m):
    """Trimmed close along the jaw."""
    mane(m, radians(85), cheek_line(1.494, 1.642, 0.70), lower_line(1.446, 1.535), 0.015, 0.92, 15, 0.20, 0.92, 3, back=0.012, rows=8)


@part("face.forkbeard")
def forkbeard(m):
    """Parted under the chin into two points."""
    mane(m, radians(84), cheek_line(), lambda a: 1.320 + 0.070 * 2.718 ** (-(turn(a) / 0.13) ** 2) + 0.225 * smooth((turn(a) - 0.18) / 1.22), 0.034, 0.62, 8, 0.22, 0.78, 4, -0.006, 0.018, rows=14)


@part("face.braidbeard")
def braidbeard(m):
    """Full on the jaw, with a banded plait from the chin and a thin one at each side."""
    mane(m, radians(84), cheek_line(), lower_line(1.405), 0.033, 0.76, 9, 0.20, seed=5)
    at_ = beard_form(cheek_line(), lower_line(1.405), 0.028, 0.72)
    for x, top, long, wide, turns in ((-0.076, 1.424, 0.105, 0.036, 5), (0.076, 1.424, 0.105, 0.036, 5), (0.0, 1.420, 0.165, 0.056, 6)):
        front = at_(asin(max(min(x / 0.13, 1), -1)), 0.9, 0.014).y
        chain = curve([(x, front + 0.012, top), (x * 0.94, front - 0.004, top - long * 0.5), (x * 0.9, front + 0.008, top - long)], turns * 2)
        for i, p in enumerate(chain[:-1]):
            # The strands lie over each other left and right by turns.
            g, f = (1 if i % 2 else -1), i / (turns * 2)
            size = wide * (1 - 0.35 * f)
            low = chain[i + 1] - p
            way = Vector((g * size * 0.34, -0.004, 0))
            whisker(m, curve([p + way * 1.5 - low * 0.9, p + way * 1.1 + Vector((0, -0.006, 0)), p - way * 0.1 + low * 0.9, p - way * 0.9 + low * 1.7], 6), size * 0.82, seed=60 + i, thick=0.50, tip=2.4, root=0.55, v=(0.62, 0.20))
        end = chain[-1]
        ring(m, end + Vector((0, 0, 0.004)), wide * 0.36, wide * 0.32, 0.0050, beard_weights, "metal", tall=0.010, ink=0.0022)
        for k in (-1, 0, 1):
            whisker(m, [end + Vector((k * wide * 0.10 * (1 + i), -0.002, -0.012 * i)) for i in range(4)], wide * 0.42, seed=80 + k, thick=0.6, root=0.7)


@part("face.chops")
def chops(m):
    """Mutton chops: thick on the cheeks, with the chin shaved."""
    at_ = beard_form(lambda a: 1.645 - 0.085 * smooth((1.36 - turn(a)) / 0.70), lambda a: 1.500 + 0.020 * smooth((turn(a) - 1.1) / 0.4), 0.0, 0.98)
    for side, _ in SIDES:
        # Swept forward from the ear as it falls.
        def place(s, f):
            return side * mix(1.06 - 0.30 * smooth(f), 1.50 - 0.16 * smooth(f), (side * s + 1) / 2), f

        def thick(s, f):
            return 0.020 * smooth(f / 0.5) ** 0.7 * (1 - 0.5 * smooth((f - 0.6) / 0.4)) * (1 - 0.85 * smooth((abs(s) - 0.4) / 0.6)) + 0.0015
        brushed(m, at_, place, thick, 4, 0.34, 0.004, (), 9, None, 6)


@part("face.goatee")
def goatee(m):
    """A soft round tuft on the chin."""
    mane(m, 0.42, lambda a: 1.494 - 0.010 * smooth(turn(a) / 0.42), lambda a: mix(1.415, 1.455, smooth(turn(a) / 0.42)), 0.018, 0.80, 5, 0.26, 0.80, 11, back=0.014, rows=9)


@part("face.vandyke")
def vandyke(m):
    """A narrow chin beard drawn to a point, and a tuft under the lip."""
    mane(m, 0.32, lambda a: 1.484 - 0.010 * smooth(turn(a) / 0.32), lambda a: mix(1.362, 1.440, smooth(turn(a) / 0.32)), 0.017, 0.42, 3, 0.20, 0.70, 12, back=0.014, rows=11)
    brushed(m, lip_skin, lambda s, f: (s * 0.009 * (1 - 0.75 * f), mix(1.507, 1.485, f)), lambda s, f: 0.005 * sin(pi * (0.1 + 0.8 * min(f, 1))) * (1 - s * s) + 0.001, 1, 0, 0, (), 6, None, 13, 8)


def lip_skin(x, z, lift=0.0):
    """The face as a surface for `tuft`; below the chin it goes straight on down."""
    p = on_face(x, max(z, 1.480), lift)
    p.z += min(z - 1.480, 0)
    return p


def sweep(m, upper, lower, high, grooves=(0.36, 0.68), seed=0, steps=16, rows=6, size=1.28):
    """A moustache of two swept halves, between the paths `upper` and `lower` given as (across, up) from the middle out."""
    top, low = (curve([(x * size, 0, 1.533 + (z - 1.533) * size) for x, z in line], 24) for line in (upper, lower))

    def place(s, f):
        k = min(abs(s) * 24, 23.999)
        n = int(k)
        p = top[n].lerp(top[n + 1], k - n).lerp(low[n].lerp(low[n + 1], k - n), f)
        return (p.x if s >= 0 else -p.x), p.z

    def thick(s, f):
        # A soft roll, pinched under the nose and fading to the tips.
        return high * sin(pi * min(max(f, 0), 1)) ** 0.7 * (0.55 + 0.45 * smooth(abs(s) / 0.22)) * (1 - 0.55 * smooth((abs(s) - 0.5) / 0.5)) + 0.0012
    lines = [[(side * (0.10 + 0.10 * i), f), (side * 0.45, f), (side * (0.88 - 0.12 * i), mix(f, 0.5, 0.3))] for side in (-1, 1) for i, f in enumerate(grooves)]
    brushed(m, lip_skin, place, thick, 1, 0, 0, lines, rows, None, seed, steps * 2, 0.0032, (0.74, 0.50))


def droop(m, half, top, low, high, locks, tooth, spread=1.75, seed=0):
    """A moustache combed down over the lip from under the nose, `half` as wide as it is at the lower edge."""
    def place(s, f):
        x = s * half * mix(1 / spread, 1, max(f, 0) ** 0.8)
        # Rounded shoulders, and corners that hang a little lower than the middle.
        return x, mix(top - 0.010 * s * s, low + 0.004 * (1 - s * s) + 0.010 * smooth((abs(s) - 0.72) / 0.28), f)

    def thick(s, f):
        return high * sin(pi * min(0.04 + max(f, 0) * 0.80, 1)) ** 0.7 * (1 - 0.75 * smooth((abs(s) - 0.55) / 0.45)) * (0.75 + 0.25 * smooth(abs(s) / 0.2)) + 0.0012
    brushed(m, lip_skin, place, thick, locks, tooth, 0.0028, (), 9, None, seed, 6, 0.0030, (0.74, 0.50))


@part("face.moustache")
def moustache(m):
    """Natural, parted in the middle, its ends just turning up."""
    sweep(m, ((0.000, 1.543), (0.022, 1.547), (0.046, 1.540), (0.066, 1.535), (0.082, 1.543)),
          ((0.000, 1.532), (0.020, 1.525), (0.042, 1.519), (0.064, 1.522), (0.082, 1.542)), 0.012)


@part("face.handlebar")
def handlebar(m):
    """Long and waxed, the ends curled up."""
    sweep(m, ((0.000, 1.543), (0.022, 1.546), (0.050, 1.535), (0.074, 1.530), (0.089, 1.541), (0.086, 1.555), (0.077, 1.553)),
          ((0.000, 1.532), (0.020, 1.526), (0.048, 1.518), (0.078, 1.517), (0.099, 1.538), (0.090, 1.564), (0.076, 1.555)), 0.011, (0.36, 0.68), steps=26, size=1.22)


@part("face.walrus")
def walrus(m):
    """Bushy, hanging over the mouth and past its corners."""
    droop(m, 0.098, 1.552, 1.492, 0.020, 8, 0.24, 1.9, 23)


@part("face.chevron")
def chevron(m):
    """Broad, and trimmed straight above the lip."""
    droop(m, 0.070, 1.549, 1.515, 0.013, 8, 0.18, 1.5, 24)


@part("face.pencil")
def pencil(m):
    """A thin line along the lip."""
    sweep(m, ((0.002, 1.533), (0.020, 1.536), (0.036, 1.531), (0.050, 1.524)), ((0.002, 1.530), (0.020, 1.530), (0.036, 1.525), (0.050, 1.523)), 0.005, (), rows=4, size=1.25)


@part("face.horseshoe")
def horseshoe(m):
    """Across the lip and straight down both sides of the mouth to the jaw."""
    sweep(m, ((0.000, 1.544), (0.022, 1.548), (0.048, 1.538), (0.060, 1.516), (0.061, 1.490), (0.054, 1.462)),
          ((0.000, 1.533), (0.020, 1.530), (0.036, 1.522), (0.039, 1.506), (0.040, 1.486), (0.050, 1.462)), 0.012, steps=22, size=1.16)


# --- extras -----------------------------------------------------------------------------------

@part("extra.apron")
def apron(m):
    """A bib apron with a frilled hem, two pockets and a bow behind."""
    chest = lambda z, a, g: oval(TORSO, z, a, 0.032 + g)
    lap = lambda z, a, g: pleat(z, a, 0.026 + g + 0.010 * smooth((1.0 - z) / 0.3) * abs(sin(a * 2)) ** 2)
    first = len(m.faces)
    slab(m, lambda u, v, g: chest(mix(1.035, 1.322, v) - 0.012 * v * cos((u - 0.5) * pi), radians(mix(-1, 1, u) * mix(46, 34, v)), g), 12, 8, "accent", torso_weights, 0.009)
    bib = Cloth(m, first)
    first = len(m.faces)
    slab(m, lambda u, v, g: lap(mix(0.705 + 0.030 * abs(u * 2 - 1) ** 3, 1.045, v), radians(mix(-70, 70, u)), g), 40, 7, "accent", hang, 0.009, tone=pleat_tone(9))
    skirt_ = Cloth(m, first)
    # The frill, along the hem only as far as the apron goes.
    frills = around(109, radians(-70), radians(70))
    def frill(a, f, g):
        z = 0.712 + 0.030 * abs(a / radians(70)) ** 3 - 0.040 * f
        return lap(z, a, g + 0.004 + 0.0095 * f * cos(a * 27)) - Vector((0, 0, 0.004 * f * cos(a * 54)))
    m.loft([*[([frill(a, f, 0) for a in frills], hang) for f in (0, 0.5, 1)], *[([frill(a, f, -0.006) for a in frills], hang) for f in (1, 0)]], "accent", closed=False, tone=[0.78, 0.94, 1.04, 0.7, 0.6], ink=FINE)
    binding(m, [lap(0.714 + 0.030 * abs(a / radians(70)) ** 3, a, 0.004) for a in frills[::3]], "trim", 0.0046, 1.0, hang)
    waist = both("Hips", "Spine", .3)
    first = len(m.faces)
    m.loft([([oval(SKIRT, 1.040 + dz, a, g) for a in around(36)], waist)
            for dz, g in ((-0.024, 0.022), (-0.022, 0.038), (0.020, 0.042), (0.022, 0.026))], "trim", ink=FINE)
    tape = Cloth(m, first)
    for dz in (-0.014, 0.012):
        for a in range(-180, 180, 60):
            stitches(m, tape, [oval(SKIRT, 1.040 + dz, radians(a + b), 0.08) for b in (0, 30, 59)], "trim", 1.4, 0.016, 0.0014)
    t = on_torso(0, 1.180, 38, 0.142, 1, None, 0.08)
    stitches(m, bib, [t(-0.92, -0.7), t(-0.86, 0.2), t(-0.80, 0.86), ], "accent", 0.74)
    stitches(m, bib, [t(0.92, -0.7), t(0.86, 0.2), t(0.80, 0.86)], "accent", 0.74)
    crease(m, bib, [t(-0.80, 0.84), t(0, 0.76), t(0.80, 0.84)], 0.0036, "trim", 1.0, 0.0018, 8, 1.0)
    # An embroidered sprig.
    c = lambda x, y: oval(TORSO, 1.215 + y, radians(x), 0.08)
    crease(m, bib, [c(-2, -0.045), c(1, -0.010), c(0, 0.030)], 0.0026, "trim", 1.0, 0.0018, 6, 0.8)
    for g, y in ((-1, -0.022), (1, -0.008), (-1, 0.008), (1, 0.020)):
        crease(m, bib, [c(0, y), c(g * 6, y + 0.012), c(g * 11, y + 0.018)], 0.0070, "trim", 1.0, 0.0020, 6)
    p, out, blend = bib.on(c(0, 0.040), 0.003)
    m.ball(p, (0.012, 0.012, 0.004), blend, "band", facing(out), sides=10, rows=4, ink=0.0014)
    for side, _ in SIDES:
        line = curve([oval(TORSO, 1.306, side * radians(30), 0.036), oval(TORSO, 1.375, side * radians(36), 0.036),
                      Vector((side * 0.088, 0.046, 1.476)), oval(TORSO, 1.385, pi - side * radians(40), 0.036),
                      oval(TORSO, 1.29, pi - side * radians(32), 0.034), oval(TORSO, 1.16, pi - side * radians(22), 0.034),
                      oval(TORSO, 1.045, pi - side * radians(16), 0.034)], 24)
        m.tube(line, [(0.017, 0.006)] * 25, [torso_weights(p) for p in line], "accent", sides=8, tone=0.94, ink=FINE)
        button(m, bib, oval(TORSO, 1.292, side * radians(30), 0.08), "metal", 0.0105)
        pocket(m, skirt_, lambda u, v: lap(0.885 + v * 0.046, side * radians(33 + u * 15), 0.05), "accent", 0.98, 0.008, None, 0.74)
        crease(m, skirt_, [lap(0.918, side * radians(33 + b), 0.05) for b in (-14, 0, 14)], 0.0050, "trim", 1.0, 0.0100, 6, 1.0)
        for a in (12, 24, 40, 54):
            crease(m, skirt_, [lap(z, side * radians(a), 0.05) for z in (1.016, 0.985, 0.950)], 0.0036, "accent", 0.78)
    big_bow(m, oval(SKIRT, 1.040, pi, 0.052), 0.62, "accent", waist, Matrix.Rotation(pi, 3, "Z"), 1.5)


@part("extra.scarf")
def scarf(m):
    """Thick wool wound twice, striped, with a fringe."""
    chest = only("Spine2")
    for z, r, thick, tilt in ((1.434, 0.088, 0.030, 9), (1.466, 0.078, 0.025, -6)):
        first = len(m.faces)
        ring(m, (0, 0.042, z), r, r * 0.98, thick, chest, "band", Matrix.Rotation(radians(tilt), 3, "X") @ Matrix.Rotation(radians(tilt * 0.6), 3, "Y"), ink=INK, tone=0.97, n=30)
        wool = Cloth(m, first)
        for k in range(9):
            a = k * 40 + z * 900
            mid = Vector((0, 0.042, z)) + Vector((sin(radians(a)), -cos(radians(a)), 0)) * (r + 0.07)
            over = Vector((sin(radians(a + 22)), -cos(radians(a + 22)), 0)) * (r + 0.07) + Vector((0, 0.042, z))
            crease(m, wool, [mid + Vector((0, 0, 0.020)), (mid + over) / 2, over - Vector((0, 0, 0.018))], 0.0048, "band", 0.76)
    knot = Vector((0.024, -0.078, 1.416))
    for end, start in ((Vector((-0.034, -0.128, 1.262)), 0.0), (Vector((0.074, -0.124, 1.300)), 0.1)):
        first = len(m.faces)
        path = curve([knot, knot.lerp(end, 0.4) + Vector((0, -0.020, 0)), knot.lerp(end, 0.75) + Vector((0, -0.008, 0)), end], 9)
        m.tube(path, [(mix(0.018, 0.040, smooth(i / 5)), 0.011) for i in range(10)], [chest if i < 5 else both("Spine2", "Spine1") for i in range(10)], "band", sides=10, tone=0.95)
        tail_ = Cloth(m, first)
        way = (path[9] - path[7]).normalized()
        across = way.cross(Vector((0, -1, 0))).normalized()
        for d in (0.022, 0.036, 0.062):
            p = path[9] - way * d
            crease(m, tail_, [p + across * w + Vector((0, -0.05, 0)) for w in (-0.036, 0, 0.036)], 0.0046 if d != 0.036 else 0.0026, "white", 1.0, 0.0020, 6, 1.0)
        for w in (-0.030, -0.018, -0.006, 0.006, 0.018, 0.030):
            q = path[9] + across * w
            m.tube([q - way * 0.006, q + way * 0.018, q + way * 0.034 + across * w * 0.15], [0.0052, 0.0056, 0.0016], both("Spine2", "Spine1"), "band", sides=6, ink=0.0022, tone=0.9)
    m.ball(knot, (0.030, 0.023, 0.027), chest, "band", ink=FINE)


@part("extra.satchel")
def satchel(m):
    """A saddle-stitched flap bag on the right hip, its strap over the left shoulder."""
    hips = only("Hips")
    tilt = Matrix.Rotation(radians(-48), 3, "Z") @ Matrix.Rotation(radians(5), 3, "X")
    center = Vector((-0.180, -0.116, 0.896))
    place = lambda x, y, z: center + tilt @ Vector((x, y, z))
    # The bag, rounder below; the flap falls over its front in a curve.
    rings = []
    for y, s in ((0.042, 0.92), (0.038, 1.0), (-0.034, 1.0), (-0.040, 0.94)):
        rings.append(([place(0.098 * s * bend(cos(a), 3.4), y, 0.088 * s * bend(sin(a), 3.4 if sin(a) > 0 else 2.7) - 0.004) for a in around(28)], hips))
    m.loft(rings, "leather", ends=(True, True), tone=[0.8, 0.86, 0.90, 0.92])
    ring_ = [place(0.0985 * bend(cos(a), 3.4), -0.036, 0.0885 * bend(sin(a), 3.4 if sin(a) > 0 else 2.7) - 0.004) for a in around(28)]
    binding(m, ring_, "leather", 0.0052, 1.25, lambda p: hips, True)
    def flap(u, v, g):
        x = u * 2 - 1
        low = -0.030 - 0.030 * (1 - abs(x) ** 2.6)
        turn_ = min(v / 0.35, 1)
        y = mix(0.040, -0.048, turn_)
        z = 0.088 + 0.010 * sin(pi * turn_) if v <= 0.35 else mix(0.088, low, (v - 0.35) / 0.65)
        return place(x * mix(0.101, 0.104, v), y - 0.004 * sin(pi * v) + (g if v > 0.2 else 0), z + (-g if v <= 0.2 else 0) * -1)
    first = len(m.faces)
    slab(m, flap, 12, 14, "leather", hips, -0.007, tone=1.12)
    cover = Cloth(m, first)
    trace = [flap(0.5 + (x * 0.88) / 2, 0.35 + 0.65 * s, 0) + tilt @ Vector((0, -0.03, 0)) for x, s in ((-1, 0.05), (-1, 0.5), (-0.92, 0.80), (-0.5, 0.90), (0, 0.91), (0.5, 0.90), (0.92, 0.80), (1, 0.5), (1, 0.05))]
    stitches(m, cover, trace, "leather", 2.1, 0.012, 0.0017)
    crease(m, cover, [place(-0.080, -0.09, 0.066), place(-0.030, -0.09, 0.074), place(0.030, -0.09, 0.070)], 0.0055, "leather", 1.5, 0.0014)
    # The strap that shuts it.
    m.box(place(0, -0.056, -0.026), (0.0145, 0.005, 0.050), hips, "leather", tilt, ink=0.002, tone=0.78)
    frame = [place(0.021 * bend(cos(a), 5), -0.063, -0.034 + 0.017 * bend(sin(a), 5)) for a in around(16)]
    m.tube([*frame, frame[0]], [0.0040] * 17, hips, "metal", sides=6, ends=(False, False), ink=0.0018)
    m.tube([place(0, -0.063, -0.050), place(0, -0.066, -0.020)], [0.0028] * 2, hips, "metal", sides=6, ink=0.0014)
    # A sprig tucked under the flap.
    for x, g in ((0.066, 0.35), (0.080, 0.05)):
        leaf(m, place(x, -0.046, 0.082), tilt @ Vector((0.2, -1, 0.1)), tilt @ Vector((g, -0.1, 1)), 0.052, 0.013, weights=hips)
    for x in (-0.100, 0.100):
        hoop = [place(x * 1.02, 0.016 * bend(cos(a), 4), 0.074 + 0.016 * bend(sin(a), 4)) for a in around(12)]
        m.tube([*hoop, hoop[0]], [0.0040] * 13, hips, "metal", sides=6, ends=(False, False), ink=0.0018)
    sling(m, place(0.094, 0.0, 0.086), place(-0.094, 0.0, 0.086), 1, "leather", hips)


@part("extra.backpack")
def backpack(m):
    """A canvas rucksack: a buckled flap, side pockets, a bedroll and a tin mug."""
    chest = both("Spine1", "Spine2")
    center = oval(TORSO, 1.205, pi, 0.118)
    place = lambda x, y, z: center + Vector((x, y, z))
    rings = []
    for z, s, d in ((-0.140, 0.90, 0.86), (-0.132, 1.0, 1.0), (-0.060, 1.04, 1.08), (0.030, 1.0, 1.02), (0.100, 0.92, 0.90), (0.124, 0.80, 0.74)):
        rings.append(([place(0.124 * s * bend(cos(a), 3.2), 0.072 * d * bend(sin(a), 3.2), z) for a in around(30)], chest))
    first = len(m.faces)
    m.loft(rings, "accent", ends=(True, True), tone=[0.80, 0.90, 0.98, 1, 1, 1])
    sack = Cloth(m, first)
    for a, low, high, lean in ((40, -0.110, -0.050, 6), (140, -0.110, -0.040, -7), (15, -0.100, -0.02, 5), (165, -0.100, -0.03, -5)):
        crease(m, sack, [place(0.2 * cos(radians(a + b)), 0.2 * sin(radians(a + b)), z) for b, z in ((0, low), (lean * 0.4, (low + high) / 2), (lean, high))], 0.0055, "accent", 0.76)
    # The flap, over the top and down the back.
    def flap(u, v, g):
        x = u * 2 - 1
        t = min(v / 0.55, 1) * pi / 2
        y, z = -0.050 + 0.146 * sin(t), 0.086 + 0.062 * cos(t)
        if v > 0.55:
            z = mix(0.086, -0.012 - 0.018 * (1 - x * x), (v - 0.55) / 0.45)
        return place(x * mix(0.118, 0.128, v), y + g * sin(t), z + g * cos(t))
    first = len(m.faces)
    slab(m, flap, 12, 14, "leather", chest, 0.009, tone=1.12)
    cover = Cloth(m, first)
    stitches(m, cover, [place(x, 0.16, z) for x, z in ((-0.114, 0.074), (-0.114, 0.010), (-0.080, -0.006), (0, -0.019), (0.080, -0.006), (0.114, 0.010), (0.114, 0.074))], "leather", 2.0, 0.013, 0.0017)
    # A front pocket with its own flap, and one at each side.
    m.box(place(0, 0.086, -0.078), (0.074, 0.026, 0.048), chest, "accent", soft=0.6, ink=FINE, tone=0.94)
    m.box(place(0, 0.092, -0.046), (0.078, 0.027, 0.017), chest, "leather", soft=0.6, ink=FINE, tone=1.10)
    m.ball(place(0, 0.121, -0.052), (0.0085, 0.004, 0.0085), chest, "metal", sides=10, rows=5, ink=0.0018)
    for side, _ in SIDES:
        m.box(place(side * 0.134, 0.004, -0.070), (0.026, 0.048, 0.052), chest, "accent", soft=0.7, ink=FINE, tone=0.92)
        ring(m, place(side * 0.134, 0.004, -0.018), 0.025, 0.044, 0.0055, chest, "leather", ink=0.0022)
        m.box(place(side * 0.062, 0.105, 0.008), (0.0115, 0.006, 0.050), chest, "leather", ink=0.002, tone=0.74)
        frame = [place(side * 0.062 + 0.017 * bend(cos(a), 5), 0.113, -0.004 + 0.014 * bend(sin(a), 5)) for a in around(14)]
        m.tube([*frame, frame[0]], [0.0038] * 15, chest, "metal", sides=6, ends=(False, False), ink=0.0018)
        line = curve([place(side * 0.080, -0.050, 0.120), Vector((side * 0.100, 0.060, 1.482)), oval(TORSO, 1.385, side * radians(48), 0.042), oval(TORSO, 1.270, side * radians(62), 0.044),
                      oval(TORSO, 1.165, side * radians(96), 0.044), place(side * 0.100, -0.040, -0.100)], 20)
        first = len(m.faces)
        m.tube(line, [(0.0195, 0.0085)] * 21, [torso_weights(p) for p in line], "leather", sides=10, ink=FINE, tone=1.0)
        p = oval(TORSO, 1.215, side * radians(76), 0.058)
        m.box(p, (0.022, 0.012, 0.005), torso_weights, "metal", facing(p - Vector((0, 0.04, p.z))), ink=0.0018)
    # The bedroll: a spiral at each end, strapped on.
    roll = center + Vector((0, 0.006, 0.196))
    first = len(m.faces)
    m.tube([roll + Vector((x, 0, 0)) for x in (-0.164, -0.160, -0.08, 0, 0.08, 0.160, 0.164)], [0.042, 0.050, 0.049, 0.051, 0.049, 0.050, 0.042], chest, "top", sides=20, across=(0, 1, 0))
    wool = Cloth(m, first)
    for side, _ in SIDES:
        coil = [roll + Vector((side * 0.1655, r_ * cos(t), r_ * sin(t))) for r_, t in ((0.040 * (1 - i / 26), i * 0.62) for i in range(24))]
        m.tube(coil, [0.0030] * 24, chest, "top", sides=5, tone=0.62, ink=0)
        for x in (0.118, 0.132):
            ring(m, roll + Vector((side * x, 0, 0)), 0.0505, 0.0505, 0.0032, chest, "band", Matrix.Rotation(radians(90), 3, "Y"), ink=0, n=20)
        ring(m, roll + Vector((side * 0.072, 0, 0)), 0.052, 0.052, 0.006, chest, "leather", Matrix.Rotation(radians(90), 3, "Y"), tone=0.9, tall=0.011, n=20)
    # The mug, hung from the side.
    cup = place(0.176, 0.040, -0.020)
    m.tube([cup + Vector((0, 0, z)) for z in (-0.026, -0.024, 0.024, 0.026)], [0.018, 0.021, 0.022, 0.020], chest, "white", sides=14, ink=0.0026)
    ring(m, cup + Vector((0, 0, 0.026)), 0.0215, 0.0215, 0.0026, chest, "band", n=14, ink=0)
    ear = [cup + Vector((0.020 + 0.014 * sin(t), 0, 0.016 * cos(t))) for t in around(8, 0, pi)]
    m.tube(ear, [0.0034] * 8, chest, "white", sides=6, ink=0.0018)


@part("extra.tie")
def tie_(m):
    """A striped necktie, for under a collar."""
    first = len(m.faces)
    knot = oval(TORSO, 1.402, 0, 0.022)
    line = [oval(TORSO, z, 0, 0.024) for z in (1.395, 1.330, 1.250, 1.165, 1.130, 1.096)]
    m.tube(line, [(w, 0.0060) for w in (0.013, 0.021, 0.028, 0.035, 0.026, 0.002)], [torso_weights(p) for p in line], "band", sides=8, ink=FINE)
    silk = Cloth(m, first)
    for z in (1.345, 1.300, 1.255, 1.210, 1.165):
        w = mix(0.018, 0.032, (1.345 - z) / 0.18)
        a = degrees(asin(w / 0.17))
        crease(m, silk, [oval(TORSO, z - 0.012, radians(-a), 0.06), oval(TORSO, z, 0, 0.06), oval(TORSO, z + 0.012, radians(a), 0.06)], 0.0050, "white", 1.0, 0.0018, 5, 1.0)
    m.box(knot, (0.019, 0.013, 0.017), only("Spine2"), "band", soft=0.6, ink=FINE, tone=0.94)


@part("extra.gloves")
def gloves(m):
    """Work gloves with a flared cuff, stitched over the knuckles."""
    for side, _ in SIDES:
        name, path, radii, weights = limb(side)
        shape = Mesh()
        hand(shape, side, 0.0075)
        hide = m.fuse(shape, "leather", voxel=0.0058, rounds=3, faces=900)
        wrist, knuckle = at(name + "Hand"), at(name + "HandMiddle1")
        away = Vector((side, 0, 0))
        for finger in ("Index", "Middle", "Ring"):
            k = at(f"{name}Hand{finger}1")
            crease(m, hide, [k.lerp(wrist, f) + away * 0.08 for f in (0.05, 0.30, 0.55)], 0.0022, "leather", 1.7, 0.0014, 6, 0.6)
        way = facing(path[9] - path[8])
        r = radii[8] + 0.012
        m.loft([([path[8] + way @ Vector(((r + g) * cos(a), (r + g) * sin(a), z)) for a in around(20)], weights[8]) for z, g in ((0.036, -0.012), (0.036, 0.0), (0.010, 0.002), (-0.032, 0.014), (-0.036, 0.012), (-0.030, 0.002))],
               "leather", tone=[0.6, 1.0, 1.15, 1.2, 0.9, 0.5], ink=FINE)
        ring(m, path[8] + way @ Vector((0, 0, 0.014)), r + 0.003, r + 0.003, 0.0040, weights[8], "metal", way, n=18, ink=0.0016)


# --- the hemp leaf ----------------------------------------------------------------------------

# The leaflets of a hemp leaf: degrees from its tip, and length against the middle one.
FINGERS = ((122, 0.36), (-122, 0.36), (82, 0.64), (-82, 0.64), (41, 0.88), (-41, 0.88), (0, 1.0))


def hemp_print(m, cloth, place, size, paint="trim", tone=1.0, lift=0.0026, vein=0.74, spin=0.0):
    """A hemp leaf printed on cloth. `place(x, y)` gives points near it, in metres from where the leaflets meet."""
    def ray(a, *spots):
        a = radians(a + spin)
        return [place(size * f * sin(a) + size * o * cos(a), size * f * cos(a) - size * o * sin(a)) for f, o in spots]
    for k, (a, long) in enumerate(FINGERS):
        crease(m, cloth, ray(a, (0.02, 0), (0.5 * long, 0), (long, 0)), size * (0.055 + 0.070 * long), paint, tone * (0.92 + 0.08 * (k % 2)), lift + 0.0003 * k, 7)
        if vein:
            crease(m, cloth, ray(a, (0.06, 0), (0.45 * long, 0), (0.84 * long, 0)), size * 0.014, paint, tone * vein, lift + 0.0036, 4, 0.4)
    crease(m, cloth, ray(180, (-0.02, 0), (0.22, 0.02), (0.44, 0.07)), size * 0.034, paint, tone * 0.86, lift, 4, 0.7)


def hemp_leaf(m, p, out, up, size, paint="hemp", weights=None, tone=1.0, fingers=7):
    """A whole hemp leaf with body: leaflets fanned from `p` toward `up`, facing `out`."""
    out = out.normalized()
    up = (up - out * up.dot(out)).normalized()
    side = up.cross(out)
    for k, (a, long) in enumerate(FINGERS[7 - fingers:]):
        a = radians(a)
        leaf(m, p + out * (0.0012 * k), out, up * cos(a) + side * sin(a), size * long, size * (0.050 + 0.055 * long), paint, weights, tone * (0.90 + 0.10 * (k % 2)))
    m.tube([p - up * size * 0.34, p + out * 0.002], [size * 0.020, size * 0.028], weights or H, paint, sides=6, tone=tone * 0.8, ink=0.0016)


def bud(m, p, up, size, weights, tone=1.0):
    """A flower of hemp: a plump cone of scales, two small leaves and its amber hairs."""
    turned_ = facing(up)
    rings, n = [], 15
    for i in range(9):
        f = i / 8
        r = size * 0.44 * max(sin(pi * (0.16 + 0.80 * f)) ** 0.8, 0.05)
        rings.append(([p + turned_ @ Vector((r * (1 + 0.16 * cos(3 * a + i * pi)) * cos(a), r * (1 + 0.16 * cos(3 * a + i * pi)) * sin(a), size * 1.25 * f)) for a in around(n)], weights))
    m.loft(rings, "bud", ends=(True, True), tone=[tone * (0.80 + 0.20 * i / 8 + 0.07 * (i % 2)) for i in range(9)], ink=0.0026)
    for k in range(7):
        a, f = k * 2.4, 0.22 + 0.10 * k
        r = size * 0.47 * sin(pi * (0.16 + 0.80 * f)) ** 0.8
        root = p + turned_ @ Vector((r * cos(a), r * sin(a), size * 1.25 * f))
        m.tube([root, root + turned_ @ Vector((size * 0.10 * cos(a + 0.5), size * 0.10 * sin(a + 0.5), size * 0.10))], [size * 0.030, size * 0.014], weights, "metal", sides=5, ink=0, tone=0.92)
    for a in (0.4, 2.5, 4.6):
        way = turned_ @ Vector((cos(a), sin(a), 0.75))
        leaf(m, p + turned_ @ Vector((size * 0.24 * cos(a), size * 0.24 * sin(a), size * 0.10)), turned_ @ Vector((-0.6 * cos(a), -0.6 * sin(a), 1)), way, size * 0.72, size * 0.13, "hemp", weights, tone)


def hemp_plant(m, base, top, size, weights, tiers=4):
    """A young plant from `base` to `top`: leaves in crossed pairs, smaller upward, and a flower at the tip."""
    base, top = Vector(base), Vector(top)
    stem = [base, base.lerp(top, 0.5) + Vector((0.006, 0, 0)), top]
    m.tube(curve(stem, 6), [size * 0.075 * (1 - 0.09 * i) for i in range(7)], weights, "hemp", sides=7, tone=0.74, ink=FINE)
    for t in range(tiers):
        p = base.lerp(top, 0.20 + 0.68 * t / max(tiers - 1, 1))
        for k in range(3):
            a = t * 1.05 + k * 2 * pi / 3
            way = Vector((cos(a), sin(a), 0.80 - 0.04 * t + 0.25 * (t == tiers - 1)))
            face = Vector((-0.80 * cos(a), -0.80 * sin(a), 1))
            root = p + way.normalized() * size * 0.42
            m.tube([p, root], [size * 0.030, size * 0.026], weights, "hemp", sides=6, tone=0.8, ink=0.0016)
            hemp_leaf(m, root, face, way, size * (1.15 - 0.15 * t), "hemp", weights, 0.88 + 0.07 * t, 5)
    bud(m, top - Vector((0, 0, size * 0.1)), top - base, size * 0.72, weights)


# --- more of the wardrobe ---------------------------------------------------------------------

def banding(m, cloth, points, half, paint, tone=1.0, lift=0.006, count=16, ink=0.0022):
    """A flat band of cloth laid along a line on a garment."""
    line = [cloth.on(p, lift) for p in curve(points, count)]
    rings = []
    for i, (p, out, blend) in enumerate(line):
        along = line[min(i + 1, count)][0] - line[max(i - 1, 0)][0]
        side = along.cross(out).normalized() * half
        a, b = (cloth.on(p + side * g + out * 0.02, lift)[0] for g in (-1, 1))
        rings.append(([a - out * (lift + 0.002), a, p + out * 0.001, b, b - out * (lift + 0.002)], blend))
    first = len(m.faces)
    m.loft(rings, paint, ends=(True, True), tone=tone, ink=ink)
    return Cloth(m, first)


def taut(end, side, behind, grow=0.046, steps=40):
    """A strap pulled tight from the top of a shoulder to `end`: dead straight seen from the front, and
    as close to the body as it can be without bending inward."""
    top, way = Vector((side * 0.094, 0.046, 1.484)), 1 if behind else -1
    knots = [(0.0, top.y * way), (1.0, end.y * way)]
    for i in range(1, steps):
        p = top.lerp(end, i / steps)
        rx, ry, cy = table(TORSO, p.z)
        wide = abs(p.x) / (rx + grow)
        if wide < 1 and p.z < 1.40:
            knots.append((i / steps, way * cy + (ry + grow) * (1 - wide ** 2.3) ** (1 / 2.3)))
    # Over the round of the shoulder.
    f = (top.z - 1.424) / (top.z - end.z)
    knots.append((f, 0.138 if behind else 0.040))
    hull = []
    for k in sorted(knots):
        while len(hull) > 1 and (hull[-1][0] - hull[-2][0]) * (k[1] - hull[-2][1]) >= (hull[-1][1] - hull[-2][1]) * (k[0] - hull[-2][0]):
            hull.pop()
        hull.append(k)

    def out(f):
        for (a, u), (b, v) in zip(hull, hull[1:]):
            if f <= b:
                return mix(u, v, (f - a) / (b - a))
        return hull[-1][1]
    line = []
    for i in range(23):
        p = top.lerp(end, i / 22)
        p.y = way * out(i / 22)
        line.append(p)
    return line


def sling(m, front, back, side, paint, low, half=0.0175, tone=1.0, thread=2.0):
    """A bag's strap: from its `front` ring over the shoulder on `side` and down to its `back` ring."""
    for end, behind in ((front, False), (back, True)):
        shoulder_strap(m, taut(end, side, behind), paint, half, 22, tone, thread, low)


def shoulder_strap(m, points, paint, half=0.0175, count=22, tone=1.0, thread=2.0, low=None):
    """A strap over the shoulder, lying flat to the body; below the waist it moves with `low`."""
    line = points if len(points) == count + 1 else curve(points, count)
    rings = []
    for i, p in enumerate(line):
        along = (line[min(i + 1, count)] - line[max(i - 1, 0)]).normalized()
        out = p - Vector((0, 0.040, p.z)) if p.z < 1.40 else Vector((0, 0, 1))
        out = (out - along * out.dot(along)).normalized()
        across = along.cross(out)
        rings.append(([p + across * (half * x) + out * (0.0045 * y) for x, y in ((-1, -1), (-1, 1), (1, 1), (1, -1))], torso_weights(p) if p.z > 1.0 or not low else low))
    first = len(m.faces)
    m.loft(rings, paint, ends=(True, True), ink=FINE, tone=tone)
    if thread:
        belt_ = Cloth(m, first)
        for g in (0.16, 0.84):
            edge = [points_[1].lerp(points_[2], g) for points_, _ in rings]
            stitches(m, belt_, edge[::3] + [edge[-1]], paint, thread, 0.016, 0.0014)


def coat_sleeves(m, paint, upto=8, extra=0.0, faces=1700):
    """Roomy sleeves for a coat, with their folds."""
    shape = Mesh()
    grow = (0.024, 0.030, 0.029, 0.026, 0.025, 0.027, 0.029, 0.031, 0.030)
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        shape.tube(path[:upto], [r + g + extra for r, g in zip(radii, grow)], weights[:upto], paint, sides=18)
    sleeves = m.fuse(shape, paint, faces=faces, ease=6, crumple=crumpled(upto, 0))
    for side, _ in SIDES:
        for s, a, b, drop in ((4.2, 8, 96, 0.34), (4.9, -34, 58, 0.22), (5.6, 4, 84, -0.26), (6.5, 20, 88, 0.18), (1.6, 40, 100, 0.3)):
            crease(m, sleeves, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0048, paint, 0.76)
    return sleeves


@part("top.leaftee")
def leaftee(m):
    """The tee with a big hemp leaf on the chest and a little one on the sleeve."""
    cloth = tee(m, False)
    hemp_print(m, cloth, lambda x, y: oval(TORSO, 1.235 + y, x / 0.155, 0.06), 0.112)
    _, path, radii, _ = limb(1)
    hemp_print(m, cloth, lambda x, y: on_arm(1, 2.45 - y / 0.09, 78 + degrees(x / 0.075)), 0.036, vein=0)


@part("top.flannel")
def flannel(m):
    """A checked work shirt, worn loose with its sleeves rolled."""
    cloth = bodice(m, "top", 6, 0.022, grow=0.022, low=0.985, faces=2500, over=True)
    first = len(m.faces) - len(cloth.faces)
    arms = {side: (limb(side)[1][0], (limb(side)[1][3] - limb(side)[1][1]).normalized()) for side, _ in SIDES}
    step, band_ = 0.058, 0.021

    def sleeve(p):
        """How far down the sleeve a point is; nothing for the body."""
        root, way = arms[1 if p.x > 0 else -1]
        return (p - root).dot(way) if abs(p.x) > mix(0.176, 0.128, smooth((p.z - 1.24) / 0.15)) else None
    # The weave is cut both ways, body and sleeves apart, and the bands dyed.
    for d in (0.0, band_):
        for k in range(8):
            m.cut(first, (0, 0, 0.990 + step * k + d), (0, 0, 1), lambda p: sleeve(p) is None)
        for k in range(-3, 4):
            m.cut(first, (step * k + d - band_ / 2, 0, 0), (1, 0, 0), lambda p: sleeve(p) is None)
        for side, _ in SIDES:
            root, way = arms[side]
            for k in range(6):
                m.cut(first, root + way * (step * k + d), way, lambda p: p.x * side > 0 and sleeve(p) is not None)
            for k in range(-2, 3):
                m.cut(first, (0, 0.055 + step * k + d - band_ / 2, 0), (0, 1, 0), lambda p: p.x * side > 0 and sleeve(p) is not None)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        far = sleeve(c)
        one, two = (c.z - 0.990, c.x + band_ / 2) if far is None else (far, c.y - 0.055 + band_ / 2)
        if (one % step < band_) or (two % step < band_):
            m.paints[n] = "trim"
    cloth = Cloth(m, first)
    for side, _ in SIDES:
        cuff(m, side, 6, 0.022, 0.016, "top", 0.015, 0.94)
        _, path, radii, weights = limb(side)
        ring(m, path[4].lerp(path[5], 0.38), radii[5] + 0.033, radii[5] + 0.033, 0.011, weights[4], "trim", facing(path[5] - path[4]), n=20, ink=FINE, tall=0.013)
        pocket(m, cloth, on_torso(38, 1.262, 13, 0.034, side), "top", 1.02, 0.0062, 0.96, 0.80)
    placket(m, cloth, low=0.995, heights=(1.375, 1.305, 1.235, 1.165, 1.095, 1.030), fasten="white")
    collar(m, "top", 0.97)


@part("top.raincoat")
def raincoat(m):
    """A waxed slicker to the thigh: a hood, a storm flap, pegs on cords and turned-back cuffs."""
    cloth = bodice(m, "accent", 9, 0.026, grow=0.030, low=1.000, faces=2400, over=True)
    rumple(m, cloth, "accent", 9, 0.80, waist=False)
    armhole_seam(m, cloth, "accent")
    heights = (1.050, 1.010, 0.960, 0.905, 0.850, 0.795, 0.750)
    tail = lambda z, a, g=0.0: pleat(z, a, 0.050 + 0.16 * max(1.03 - z, 0) + g, 5)
    first = len(m.faces)
    m.loft([*[([tail(z, a) for a in around(70)], hang) for z in heights], *[([tail(z, a, -0.018) for a in around(70)], hang) for z in reversed(heights[2:])]], "accent",
           tone=[pleat_tone(5)] * 7 + [0.5] * 5)
    skirts = Cloth(m, first)
    binding(m, [tail(0.752, a, 0.001) for a in around(70)], "trim", 0.0068, weights=hang, closed=True)
    # The seam where the skirts join, taped.
    m.loft([([oval(TORSO, 1.040 + dz, a, 0.052 + g) for a in around(40)], torso_weights) for dz, g in ((-0.012, -0.006), (-0.010, 0.016), (0.010, 0.016), (0.012, -0.006))], "trim", ink=0.0022)
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.050, 1.405, (v + 1) / 2), radians(u * 9), 0.09), "accent", 1.05, 0.0065, 2, 12)
    crease(m, skirts, [tail(z, radians(8), 0.05) for z in (1.03, 0.90, 0.758)], 0.0026, "accent", 0.52, 0.0016, 10, 1.0)
    for z in (1.350, 1.270, 1.190, 1.110):
        ends = [cloth.on(oval(TORSO, z, radians(a), 0.09), 0.013) for a in (-17, 14)]
        for p, out, blend in ends:
            m.box(p - out * 0.004, (0.0090, 0.0090, 0.0030), blend, "leather", facing(out), ink=0.0018)
        for g in (-0.0045, 0.0045):
            m.tube(curve([ends[0][0] + Vector((0, 0, g)), cloth.on(oval(TORSO, z + g, 0, 0.09), 0.017)[0], ends[1][0] + Vector((0, 0, g))], 6), [0.0030] * 7, torso_weights, "white", sides=6, ink=0.0014)
        p, out, blend = cloth.on(oval(TORSO, z, radians(-4), 0.09), 0.022)
        m.tube([p + Vector((x, 0, 0)) for x in (-0.017, -0.012, 0, 0.012, 0.017)], [0.0040, 0.0064, 0.0072, 0.0064, 0.0040], blend, "wood", sides=8, across=(0, 1, 0), ink=0.0020)
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        turned_ = facing(path[8] - path[7])
        r = radii[8] + 0.030
        m.loft([([path[8] + turned_ @ Vector(((r + g) * cos(a), (r + g) * sin(a), z)) for a in around(22)], weights[8]) for z, g in ((0.030, -0.014), (0.030, 0.007), (-0.022, 0.012), (-0.024, 0.0))], "trim", tone=[0.5, 1.0, 1.0, 0.6], ink=FINE)
        patch(m, skirts, lambda u, v: tail(0.925 + v * 0.022, side * radians(54 + u * 19), 0.04), "accent", 0.90, 0.007, 5, 2)
        m.ball(tail(0.915, side * radians(54), 0.012), (0.0075, 0.004, 0.0075), hang, "metal", sides=9, rows=4, ink=0.0016)
        # The shine of wax.
        crease(m, cloth, [oval(TORSO, z, side * radians(40), 0.09) for z in (1.345, 1.28, 1.21)], 0.0085, "accent", 1.35, 0.0016)
        crease(m, skirts, [tail(z, side * radians(33), 0.04) for z in (0.90, 0.85, 0.80)], 0.0075, "accent", 1.35, 0.0016)
    hood(m, "accent", "trim")


@part("top.kimono")
def kimono(m):
    """A short crossed robe with wide sleeves and a broad sash, blossoms at its hem."""
    cloth = bodice(m, "top", 3, 0.022, grow=0.018, low=1.000, faces=1900, folds=False)
    # The bare throat, then the crossed collar over it: left over right.
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.305, 1.444, (v + 1) / 2), radians(u * mix(2, 44, (v + 1) / 2)), 0.05), "skin", 0.95, 0.0034, 8, 8, 0)
    for side, lift in ((-1, 0.0070), (1, 0.0105)):
        line = [Vector((0, 0.160, 1.440)), Vector((side * 0.085, 0.120, 1.445)), Vector((side * 0.110, 0.040, 1.440)), oval(TORSO, 1.392, side * radians(32), 0.05), oval(TORSO, 1.300, side * radians(4), 0.05), oval(TORSO, 1.215, side * radians(-22), 0.05), oval(TORSO, 1.140, side * radians(-38), 0.05)]
        banding(m, cloth, line, 0.0240, "trim", 1.0, lift, 20)
        banding(m, cloth, [p + Vector((side * -0.004, -0.004, 0)) for p in line], 0.0040, "white", 1.0, lift + 0.0045, 20, 0)
    skirts = lambda z, a, g=0.0: oval(SKIRT, z, a, 0.022 + 0.05 * max(1.03 - z, 0) + g)
    first = len(m.faces)
    m.loft([*[([skirts(z, a) for a in around(48)], hang) for z in (1.050, 1.0, 0.94, 0.88, 0.825)], *[([skirts(z, a, -0.012) for a in around(48)], hang) for z in (0.825, 0.95)]], "top", tone=[0.7, 0.9, 1, 1, 1, 0.5, 0.5])
    low = Cloth(m, first)
    binding(m, [skirts(0.828, a, 0.001) for a in around(48)], "trim", 0.0066, weights=hang, closed=True)
    banding(m, low, [skirts(z, radians(a), 0.04) for z, a in ((1.03, 26), (0.94, 30), (0.832, 36))], 0.0150, "trim", 1.0, 0.0050, 8)
    for a in (-30, -100, 110, 160, 215):
        for z in (0.950,):
            crease(m, low, [skirts(z + 0.05, radians(a), 0.04), skirts(z, radians(a + 3), 0.04), skirts(z - 0.05, radians(a + 2), 0.04)], 0.0046, "top", 0.80)

    def petals(on, place, size):
        for k in range(5):
            b = k * 2 * pi / 5
            crease(m, on, [place(size * 0.16 * cos(b), size * 0.16 * sin(b)), place(size * 0.55 * cos(b), size * 0.55 * sin(b)), place(size * cos(b), size * sin(b))], size * 0.30, "white", 1.0, 0.0024 + 0.0002 * k, 5)
        p, out, blend = on.on(place(0, 0), 0.0045)
        m.ball(p, (size * 0.18, size * 0.18, 0.002), blend, "metal", facing(out), sides=8, rows=3, ink=0)
    for a, z, s in ((-40, 0.872, 0.026), (-66, 0.905, 0.017), (70, 0.880, 0.024), (150, 0.875, 0.026), (196, 0.905, 0.018), (232, 0.872, 0.024)):
        petals(low, lambda x, y: skirts(z + y, radians(a) + x / 0.2, 0.04), s)
    # The sleeves: broad, cut square, open at the wrist.
    for side, _ in SIDES:
        name, path, radii, weights = limb(side)
        path = path[1:9]
        wide = [(0.066, 0.066), (0.080, 0.070), (0.092, 0.070), (0.104, 0.070), (0.110, 0.070), (0.114, 0.070), (0.124, 0.070), (0.132, 0.071)]
        shift = lambda i: Vector((side * 0.008, 0.012 * i / 7, 0))
        first = len(m.faces)
        spine = [p + shift(i) for i, p in enumerate(path)]
        m.tube(spine, wide, weights[1:9], "top", sides=26, ends=(True, False), across=(0, 1, 0))
        sleeve = Cloth(m, first)
        way = (spine[7] - spine[6]).normalized()
        hem_ = []
        for depth, grow in ((0.006, -0.004), (0.006, 0.006), (-0.030, 0.005), (-0.032, -0.002)):
            v = way.cross(Vector((0, 1, 0))).normalized()
            u = v.cross(way).normalized()
            hem_.append(([spine[7] + way * depth + u * ((0.132 + grow - 0.0) * cos(a)) + v * ((0.071 + grow) * sin(a)) for a in around(26)], weights[8]))
        m.loft(hem_, "trim", ink=FINE)
        m.loft([([spine[7] - way * d + u * ((0.130 - g) * cos(a)) + v * ((0.069 - g) * sin(a)) for a in around(26)], weights[8]) for d, g in ((-0.004, 0.0), (0.05, 0.012), (0.10, 0.045))], "trim", tone=[0.62, 0.5, 0.4], ink=0)
        petals(sleeve, lambda x, y: spine[5] + Vector((side * 0.12, x, y)), 0.027)
        petals(sleeve, lambda x, y: spine[4] + Vector((side * 0.12, x + 0.05, y)), 0.017)
        for a in (-40, 50):
            crease(m, sleeve, [spine[1] + Vector((side * 0.1, a * 0.0008, 0)), spine[3] + Vector((side * 0.12, a * 0.0012, 0)), spine[5] + Vector((side * 0.1, a * 0.0018, 0))], 0.0046, "top", 0.80)
    # The sash, its cord, and the knot behind.
    first = len(m.faces)
    m.loft([([oval(TORSO, z, a, g) for a in around(40)], torso_weights) for z, g in ((0.992, 0.030), (0.994, 0.056), (1.060, 0.050), (1.150, 0.036), (1.152, 0.018))], "band", ink=FINE)
    sash = Cloth(m, first)
    for z in (1.040, 1.112):
        for a in range(-180, 180, 60):
            crease(m, sash, [oval(TORSO, z, radians(a + b), 0.07) for b in (0, 30, 60)], 0.0018, "band", 0.72, 0.0014, 6, 1.0)
    binding(m, [oval(TORSO, 1.076, a, 0.050) for a in around(36)], "trim", 0.0062, closed=True)
    m.ball(oval(TORSO, 1.076, 0, 0.056), (0.013, 0.009, 0.013), torso_weights, "metal", sides=10, rows=6, ink=0.0018)
    m.box(oval(TORSO, 1.095, pi, 0.066), (0.070, 0.024, 0.052), torso_weights, "band", soft=0.7, ink=INK, tone=0.96)
    m.box(oval(TORSO, 1.095, pi, 0.092), (0.020, 0.008, 0.056), torso_weights, "band", soft=0.7, ink=FINE, tone=0.84)


@part("top.poncho")
def poncho(m):
    """Heavy woven wool with coloured bands, lozenges and a fringe."""
    def place(a, f, g=0.0):
        flat = smooth(min(f / 0.62, 1))
        rx, ry = 0.074 + 0.196 * flat + 0.030 * f + g, 0.070 + 0.112 * flat + 0.030 * f + g
        corner = abs(cos(a)) ** 1.6
        fall = max(f - 0.42, 0) / 0.58
        z = 1.462 - 0.075 * min(f / 0.42, 1) ** 1.5 - fall * (0.255 + 0.090 * corner)
        ripple = 1 + 0.045 * fall * sin(8 * a + 0.6)
        return Vector((bend(sin(a), 2.2) * rx * ripple, 0.046 - bend(cos(a), 2.2) * ry * ripple, z))

    def weigh(p):
        share = 0.60 * smooth((abs(p.x) - 0.145) / 0.11)
        arm = ("Left" if p.x > 0 else "Right") + "Arm"
        blend = {bone: w * (1 - share) for bone, w in torso_weights(p).items()}
        blend[arm] = blend.get(arm, 0) + share
        return blend
    n, rows = 72, 26
    first = len(m.faces)
    shade = lambda p: 0.93 + 0.09 * sin(8 * atan2(p.x, 0.046 - p.y) + 0.6) * smooth((1.38 - p.z) / 0.12)
    m.loft([*[([place(a, i / rows) for a in around(n)], weigh) for i in range(rows + 1)], *[([place(a, f, -0.010) for a in around(n)], weigh) for f in (1.0, 0.75, 0.5)]], "accent", tone=[shade] * (rows + 1) + [0.5] * 3)
    for row, paint in {6: "trim", 9: "band", 10: "band", 11: "white", 17: "trim", 18: "band", 19: "band", 20: "trim", 24: "white"}.items():
        for k in range(n):
            m.paints[first + row * n + k] = paint
    wool = Cloth(m, first)
    for k in range(20):
        a = (k + 0.5) / 20 * 2 * pi
        patch(m, wool, lambda u, v: place(a + 0.105 * u, 0.560 + 0.050 * v * (1 - abs(u)), 0.03), "white" if k % 2 else "band", 1.0, 0.0030, 4, 4, 0)
    for k in range(60):
        a = k / 60 * 2 * pi
        p = place(a, 1.0, -0.004)
        m.tube([p + Vector((0, 0, 0.004)), p - Vector((0, 0, 0.020)), p - Vector((0.002 * (-1) ** k, 0, 0.040))], [0.0062, 0.0068, 0.0020], weigh(p), "white", sides=5, ink=0.0020, tone=0.94 + 0.06 * (k % 2))
    first = len(m.faces)
    ring(m, (0, 0.046, 1.452), 0.082, 0.078, 0.019, only("Spine2"), "accent", n=28, ink=FINE, tone=0.92)
    ring(m, (0, 0.046, 1.466), 0.078, 0.074, 0.0050, only("Spine2"), "band", n=28, ink=0)


@part("top.labcoat")
def labcoat(m):
    """A grower's lab coat, worn open: a pen or two, and a leaf stitched on the pocket."""
    gap = radians(20)
    cloth = open_shell(m, "accent", 1.010, 1.418, 0.034, gap)
    angles = around(50, gap, 2 * pi - gap)
    heights = (1.040, 0.990, 0.930, 0.860, 0.790, 0.715, 0.670)
    tail = lambda z, a, g=0.0: pleat(z, a, 0.036 + 0.10 * max(1.03 - z, 0) - 0.055 * max(0.9 - z, 0) + g, 4)
    first = len(m.faces)
    outer, inner = [([tail(z, a) for a in angles], hang) for z in heights], [([tail(z, a, -0.012) for a in angles], hang) for z in reversed(heights)]
    m.loft([*outer, *inner, outer[0]], "accent", closed=False, tone=[pleat_tone(4)] * 7 + [0.6] * 7 + [pleat_tone(4)])
    skirts = Cloth(m, first)
    for z, thread in ((0.688, 0.78),):
        for a in range(24, 336, 52):
            stitches(m, skirts, [tail(z, radians(a + b), 0.05) for b in (0, 26, 51)], "accent", thread, 0.016, 0.0014)
    m.loft([([oval(TORSO, 1.034 + dz, a, 0.055 + g) for a in angles], torso_weights) for dz, g in ((-0.012, 0.0), (-0.010, 0.006), (0.010, 0.006), (0.012, 0.0))], "accent", closed=False, tone=0.9, ink=0.0022)
    coat_sleeves(m, "accent", 9, -0.002)
    for side, _ in SIDES:
        t = lambda a, z: oval(TORSO, z, side * radians(a), 0.07)
        _, path, radii, weights = limb(side)
        ring(m, path[8], radii[8] + 0.029, radii[8] + 0.029, 0.008, weights[8], "accent", facing(path[8] - path[7]), n=22, tone=0.92, ink=FINE, tall=0.014)
        inner_ = curve([(0, 0.138, 1.472), (side * 0.070, 0.120, 1.472), (side * 0.104, 0.046, 1.454), (side * 0.084, -0.042, 1.420), (side * 0.050, -0.096, 1.340), (side * 0.050, -0.108, 1.235)], 18)
        outer_ = curve([(0, 0.166, 1.430), (side * 0.098, 0.140, 1.430), (side * 0.134, 0.046, 1.424), (side * 0.122, -0.050, 1.392), (side * 0.106, -0.096, 1.330), (side * 0.056, -0.112, 1.225)], 18)
        lift = Vector((0, -0.011, 0.005))
        m.loft([([a, a + lift, a.lerp(b, 0.5) + lift * 1.5, b + lift, b], torso_weights) for a, b in zip(inner_, outer_)], "accent", ends=(True, True), tone=0.93, ink=FINE)
        crease(m, cloth, [t(150, 1.300), t(144, 1.200), t(156, 1.080)], 0.0050, "accent", 0.80)
        for z in (1.180, 1.110, 1.045):
            button(m, cloth, t(24, z), "white" if side > 0 else "metal", 0.0088)
        pocket(m, skirts, lambda u, v: tail(0.885 + v * 0.050, side * radians(56 + u * 18), 0.04), "accent", 0.97, 0.008, None, 0.76)
        binding(m, [tail(z, side * gap, 0.001) for z in (1.030, 0.94, 0.85, 0.76, 0.672)], "accent", 0.0050, 0.86, hang)
    chest_ = on_torso(47, 1.258, 14, 0.036, 1, None, 0.07)
    pocket(m, cloth, chest_, "accent", 0.97, 0.007, None, 0.76)
    hemp_print(m, cloth, lambda x, y: oval(TORSO, 1.246 + y, radians(47) + x / 0.17, 0.07), 0.034, "hemp", lift=0.0100, vein=0)
    for x, paint in ((-7, "band"), (-2, "pupil")):
        p, out, blend = cloth.on(oval(TORSO, 1.296, radians(47 + x), 0.07), 0.009)
        m.tube([p - Vector((0, 0, 0.018)), p + Vector((0, 0, 0.014)), p + Vector((0, 0, 0.018))], [0.0042, 0.0042, 0.0026], blend, paint, sides=7, ink=0.0016)
    crease(m, skirts, [tail(z, pi, 0.04) for z in (1.01, 0.84, 0.678)], 0.0036, "accent", 0.5, 0.0016, 8, 0.8)


@part("top.chef")
def chef(m):
    """A cook's jacket: two rows of buttons, a standing collar and a knotted neckerchief."""
    cloth = bodice(m, "top", 9, 0.020, grow=0.022, low=0.985, faces=2600, over=True)
    rumple(m, cloth, "top", 9, 0.82)
    armhole_seam(m, cloth, "top")
    banding(m, cloth, [oval(TORSO, z, radians(a), 0.07) for z, a in ((1.408, 26), (1.30, 25), (1.15, 22), (1.000, 20))], 0.0032, "trim", 1.0, 0.0040, 14, 0)
    for side, _ in SIDES:
        for z in (1.345, 1.275, 1.205, 1.135, 1.065):
            button(m, cloth, oval(TORSO, z, side * radians(17), 0.07), "trim", 0.0098, 0.004)
        cuff(m, side, 9, 0.018, 0.020, "top", 0.011, 1.02)
        _, path, radii, weights = limb(side)
        ring(m, path[8].lerp(path[7], 0.40), radii[8] + 0.028, radii[8] + 0.028, 0.0036, weights[8], "trim", facing(path[8] - path[7]), n=20, ink=0)
    ring(m, (0, 0.046, 1.450), 0.074, 0.070, 0.0085, only("Spine2"), "top", n=28, tall=0.021, ink=FINE)
    chest = only("Spine2")
    ring(m, (0, 0.044, 1.440), 0.090, 0.086, 0.013, chest, "band", Matrix.Rotation(radians(8), 3, "X"), n=28, ink=FINE)
    knot = Vector((0, -0.056, 1.424))
    m.ball(knot, (0.019, 0.015, 0.016), chest, "band", ink=FINE)
    for side, _ in SIDES:
        m.tube(curve([knot, knot + Vector((side * 0.030, -0.018, -0.022)), knot + Vector((side * 0.048, -0.018, -0.062))], 6), [(w, 0.006) for w in (0.008, 0.014, 0.020, 0.024, 0.022, 0.014, 0.002)], chest, "band", sides=8, ink=FINE, tone=0.94)


@part("bottom.cargo")
def cargo(m):
    """Work trousers with deep pockets on the thigh, drawn in at the ankle."""
    cloth = hips_and_legs(m, [(0.930, .096), (0.860, .102), (0.760, .102), (0.660, .098), (0.560, .094), (0.460, .096), (0.360, .102), (0.260, .104), (0.180, .100), (0.135, .084)], 3000)
    leg_creases(m, cloth, 0.17)
    seams(m, cloth, 0.17, 1.5)
    for side, _ in SIDES:
        for shift in (0,):
            pocket(m, cloth, lambda u, v: on_leg(side, 0.700 + v * 0.062, 88 + u * 32, 0.17), "bottom", 0.96, 0.014, 0.92, 1.5)
        for a in (0, 180):
            crease(m, cloth, [on_leg(side, 0.520, a - 34), on_leg(side, 0.513, a), on_leg(side, 0.520, a + 34)], 0.0020, "bottom", 0.62, 0.0014, 6, 1.0)
        weigh = leg_weights(*leg(side))
        ring(m, down_leg(side, 0.140) + Vector((side * 0.004, 0, 0)), 0.080, 0.080, 0.009, weigh, "bottom", n=24, tone=0.88, ink=FINE, tall=0.015)
        p = on_leg(side, 0.140, 80, 0.092)
        m.tube([p, p + Vector((side * 0.012, -0.006, -0.028)), p + Vector((side * 0.008, -0.010, -0.052))], [0.0034] * 3, weigh, "lace", sides=6, ink=0.0014)
    belt(m)


@part("bottom.joggers")
def joggers(m):
    """Soft tracksuit trousers: two stripes, a drawstring and ribbed ankles."""
    cloth = hips_and_legs(m, [(0.930, .092), (0.860, .097), (0.760, .094), (0.660, .087), (0.560, .080), (0.460, .078), (0.360, .076), (0.260, .072), (0.190, .070), (0.150, .062)], 2600)
    leg_creases(m, cloth, 0.18)
    for side, _ in SIDES:
        for a in (80, 100):
            crease(m, cloth, [oval(HIPS, 1.01, side * radians(a), 0.05), oval(HIPS, 0.93, side * radians(a), 0.05), *(on_leg(side, z, a, 0.17) for z in (0.82, 0.70, 0.58, 0.46, 0.34, 0.19))], 0.0056, "trim", 1.0, 0.0018, 20, 1.0)
        weigh = leg_weights(*leg(side))
        rows = ((0.112, -0.008), (0.114, 0.004), (0.135, 0.007), (0.158, 0.004), (0.160, -0.008))
        m.loft([([down_leg(side, z) + Vector((side * 0.003 + (0.057 + g + 0.0022 * cos(k * pi)) * cos(a), (0.057 + g + 0.0022 * cos(k * pi)) * sin(a), 0)) for k, a in enumerate(around(40))], weigh) for z, g in rows], "trim", ink=FINE)
        crease(m, cloth, [oval(HIPS, 1.000, side * radians(34), 0.05), oval(HIPS, 0.965, side * radians(48), 0.05), oval(HIPS, 0.925, side * radians(62), 0.05)], 0.0030, "bottom", 0.56, 0.0016, 8, 1.0)
        cord = [oval(HIPS, 1.030, side * radians(5), 0.022), oval(HIPS, 1.000, side * radians(9), 0.032), oval(HIPS, 0.955, side * radians(11), 0.026)]
        m.tube(curve(cord, 6), [0.0044] * 7, only("Hips"), "white", sides=6, ink=0.0018)
        m.ball(cord[2], (0.0062, 0.0062, 0.0090), only("Hips"), "metal", sides=8, rows=5, ink=0.0014)
    waist = both("Hips", "Spine", .3)
    m.loft([([oval(HIPS, WAIST + dz, a, 0.010 + g + 0.0018 * cos(k * pi)) for k, a in enumerate(around(80))], waist) for dz, g in ((-0.022, -0.004), (-0.020, 0.006), (0.020, 0.006), (0.022, -0.004))], "trim", ink=FINE)


@part("bottom.bells")
def bells(m):
    """Flared denim, a leaf stitched on one thigh and daisies round the hem."""
    cloth = hips_and_legs(m, [(0.930, .088), (0.860, .092), (0.760, .086), (0.660, .077), (0.560, .071), (0.470, .074), (0.380, .086), (0.280, .102), (0.180, .116), (0.090, .126)], 3000)
    leg_creases(m, cloth, 0.14)
    seams(m, cloth, 0.11, 1.6)
    hemp_print(m, cloth, lambda x, y: on_leg(1, 0.700 + y, degrees(x / 0.085), 0.12), 0.066, "trim")
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        ring(m, down_leg(side, 0.090) + Vector((side * 0.004, 0, 0)), 0.124, 0.124, 0.006, weigh, "bottom", n=30, tone=1.12, ink=FINE, tall=0.010)
        for k, a in enumerate((-150, -20, 25, 70, 115, 160)):
            # None on the inside, where the two hems meet.
            z = 0.150 + 0.020 * (k % 2)
            place = lambda x, y: on_leg(side, z + y, a + degrees(x / 0.12), 0.17)
            for q in range(6):
                b = q * pi / 3
                crease(m, cloth, [place(0.006 * cos(b), 0.006 * sin(b)), place(0.013 * cos(b), 0.013 * sin(b)), place(0.021 * cos(b), 0.021 * sin(b))], 0.0056, "white", 1.0, 0.0024 + 0.0002 * q, 3)
            p, out, blend = cloth.on(place(0, 0), 0.0040)
            m.ball(p, (0.0062, 0.0062, 0.0022), blend, "metal", facing(out), sides=8, rows=3, ink=0)
    belt(m)


@part("bottom.wide")
def wide(m):
    """Broad pleated trousers to the ankle, tied at the waist."""
    cloth = hips_and_legs(m, [(0.930, .100), (0.860, .110), (0.760, .116), (0.660, .118), (0.560, .121), (0.460, .124), (0.360, .127), (0.260, .130), (0.170, .132)], 2800, folds=lambda p: 0.0 if p.z > 0.95 else 0.0065 * smooth((0.95 - p.z) / 0.25) * sin(9 * atan2(p.x - down_leg(1 if p.x > 0 else -1, p.z).x, 0.02 - p.y)))
    for side, _ in SIDES:
        for a in (-34, 4, 42, 82, 128, 176, 222):
            crease(m, cloth, [on_leg(side, z, a, 0.17) for z in (0.86, 0.66, 0.44, 0.185)], 0.0056, "bottom", 0.74, 0.0016, 12, 0.35)
        weigh = leg_weights(*leg(side))
        ring(m, down_leg(side, 0.172) + Vector((side * 0.004, 0, 0)), 0.129, 0.129, 0.006, weigh, "bottom", n=32, tone=0.86, ink=FINE, tall=0.009)
    shins(m, ((0.36, .050), (0.27, .048), (0.18, .042), (0.10, .040)))
    waistband(m, "bottom", 1.030, 0.024, 0.008, 0.92, False)
    big_bow(m, oval(HIPS, 1.026, 0, 0.026), 0.40, "bottom", both("Hips", "Spine", .3), None, 1.2)


# --- more shoes -------------------------------------------------------------------------------

def sock(m, side, low, high, r0=0.047, r1=0.053, paint="white", stripes=()):
    """A ribbed sock from the shoe to `high`, its top turned down."""
    shin = leg_weights(*leg(side))
    rib = lambda j, i: mix(r0, r1, i / 6) + 0.0014 * cos(j * pi)
    m.loft([([down_leg(side, mix(low, high, i / 6)) + Vector((rib(j, i) * cos(t), rib(j, i) * sin(t), 0)) for j, t in enumerate(around(36))], shin) for i in range(7)], paint)
    ring(m, down_leg(side, high), r1 - 0.002, r1 - 0.002, 0.009, shin, paint, tone=0.95, n=22)
    for z, colour in stripes:
        ring(m, down_leg(side, z), mix(r0, r1, (z - low) / (high - low)) + 0.001, mix(r0, r1, (z - low) / (high - low)) + 0.001, 0.0040, shin, colour, n=22, ink=0)


def bare_foot(m, side, sole=0.030, rand="leather", low=0.008, upper="skin"):
    """A foot on an open sole: drawn toes, and the ankle."""
    made = shoe(m, side, sole, 0.80, upper=upper, heel_=0, rand=rand, thread=None, low=low)
    name, middle, across, out, weigh, skin = made
    big = 1 if across.x * side < 0 else -1
    if upper == "skin":
        for x in (0.016, -0.008, -0.028, -0.046):
            p = middle(1.05) + across * (big * x)
            crease(m, skin, [p + Vector((0, 0, sole + 0.010)), p + Vector((0, 0, sole + 0.036)), p + Vector((0, 0, sole + 0.070)) - out * 0.012], 0.0024, "skin", 0.62, 0.0014, 6, 0.4)
    a = at(name + "Foot")
    m.tube([Vector((a.x, a.y, 0.07)), Vector((a.x, a.y, 0.12))], [0.046, 0.043], only(name + "Foot"), upper)
    return (*made, big)


def vamp(m, middle, across, weigh, spans, paint, sole=0.030):
    """A broad band over the foot, through `spans` of (along, half width, height)."""
    def arc(f, w, h, g):
        return [middle(f) + across * ((w + g) * cos(a)) + Vector((0, 0, sole - 0.004 + (h + g) * sin(a) ** 0.85)) for a in (pi * k / 16 for k in range(17))]
    first = len(m.faces)
    rows = [arc(*spans[0], -0.004), *(arc(*s, 0.006) for s in spans), arc(*spans[-1], -0.004)]
    m.loft([(row, weigh) for row in rows], paint, closed=False, ink=FINE)
    return Cloth(m, first)


@part("shoes.flipflops")
def flipflops(m):
    """A foam sole and a thong between the toes."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin, big = bare_foot(m, side, 0.030, "shoes")
        root = skin.on(middle(0.90) + across * (big * 0.012) + Vector((0, 0, 0.16)), 0.004)[0]
        for g in (-1, 1):
            line = curve([root, *(skin.on(over_foot(middle, across, f, 90 - g * b), 0.005)[0] for f, b in ((0.74, 24), (0.58, 52))), middle(0.44) + across * (g * 0.056) + Vector((0, 0, 0.034))], 9)
            m.tube(line, [(0.0065 + 0.0050 * smooth(i / 5), 0.0055) for i in range(10)], [weigh(p) for p in line], "band", sides=8, ink=0.0022)
        m.ball(root + Vector((0, 0, 0.001)), (0.0095, 0.0095, 0.0070), weigh, "band", sides=9, rows=5, ink=0.0020)
        rim = [middle(f) + across * ((w * 0.8 + 0.0068) * g) + Vector((0, 0, 0.020)) for g, run in ((1, LAST), (-1, LAST[::-1])) for f, w, _ in run]
        m.tube([*rim, rim[0]], [0.0030] * (len(rim) + 1), weigh, "white", sides=5, ends=(False, False), ink=0)


@part("shoes.slides")
def slides(m):
    """Pool slides with one padded band, a hemp leaf on it, over white socks."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin, big = bare_foot(m, side, 0.034, "shoes", upper="white")
        sock(m, side, 0.108, 0.215, 0.046, 0.053, stripes=((0.178, "band"), (0.190, "band")))
        band_ = vamp(m, middle, across, weigh, ((0.44, 0.060, 0.104), (0.54, 0.066, 0.099), (0.66, 0.072, 0.090), (0.78, 0.074, 0.082)), "shoes", 0.034)
        top = middle(0.66) + Vector((0, 0, 0.125)) + out * 0.02
        hemp_print(m, band_, lambda x, y: top + across * x + out * (0.012 - y), 0.046, "band", lift=0.0024, vein=0)


@part("shoes.gladiators")
def gladiators(m):
    """Leather sandals laced to below the knee."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin, big = bare_foot(m, side, 0.028, "leather")
        shin = leg_weights(*leg(side))
        for f, w, h in ((0.44, 0.060, 0.104), (0.60, 0.066, 0.096), (0.76, 0.071, 0.085)):
            strap(m, middle, across, weigh, f, w, h, "shoes")
        line = [skin.on(over_foot(middle, across, f, 90), 0.009)[0] for f in (0.80, 0.68, 0.54, 0.40)]
        m.tube(curve(line, 8), [(0.0085, 0.0045)] * 9, [weigh(p) for p in curve(line, 8)], "shoes", sides=8, ink=0.0020)
        r = lambda z: 0.008 + (mix(0.041, 0.051, (z - 0.10) / 0.17) if z < 0.27 else mix(0.051, 0.057, (z - 0.27) / 0.10))
        spot_ = lambda z, a: down_leg(side, z) + Vector((r(z) * cos(a), r(z) * sin(a), 0))
        for g in (-1, 1):
            coil = [spot_(mix(0.118, 0.372, i / 54), -pi / 2 + g * i / 54 * 6 * pi) for i in range(55)]
            m.tube(coil, [(0.0064, 0.0040)] * 55, [shin(p) for p in coil], "shoes", sides=6, ink=0.0020, across=(0, 0, 1))
        for z in (0.112, 0.376):
            ring(m, down_leg(side, z), r(z), r(z), 0.0050, shin, "shoes", n=24, tall=0.009, ink=0.0022)
        for z in (0.118, 0.203, 0.287, 0.372):
            m.ball(spot_(z, -pi / 2) + Vector((0, -0.004, 0)), (0.0085, 0.0045, 0.0085), shin, "metal", sides=9, rows=5, ink=0.0016)


@part("shoes.geta")
def geta(m):
    """Wooden sandals on two teeth, over split-toed socks."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin, big = bare_foot(m, side, 0.040, "wood", 0.024, "white")
        sock(m, side, 0.108, 0.180, 0.046, 0.050)
        # Where the big toe parts from the rest.
        p = middle(1.04) + across * (big * 0.014)
        crease(m, skin, [p + Vector((0, 0, 0.046)), p + Vector((0, 0, 0.085)), middle(0.86) + across * (big * 0.014) + Vector((0, 0, 0.16))], 0.0030, "white", 0.55, 0.0014, 7, 0.6)
        for f in (0.26, 0.70):
            m.box(middle(f) + Vector((0, 0, 0.013)), (0.062, 0.013, 0.013), weigh, "wood", facing((0, 0, 1)) @ Matrix(((across.x, out.x, 0), (across.y, out.y, 0), (0, 0, 1))), soft=0.25, tone=0.86, ink=FINE)
        root = skin.on(middle(0.86) + across * (big * 0.014) + Vector((0, 0, 0.18)), 0.005)[0]
        for g in (-1, 1):
            line = curve([root, *(skin.on(over_foot(middle, across, f, 90 - g * b), 0.006)[0] for f, b in ((0.72, 26), (0.56, 54))), middle(0.42) + across * (g * 0.058) + Vector((0, 0, 0.044))], 9)
            m.tube(line, [0.0060 + 0.0036 * smooth(i / 5) for i in range(10)], [weigh(p) for p in line], "band", sides=8, ink=0.0022)


@part("shoes.clogs")
def clogs(m):
    """Leather clogs nailed to a wooden sole, over a sock."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.044, 1.02, "shoes", heel_=0.020, rand="wood", thread=None)
        foot, a = only(name + "Foot"), at(name + "Foot")
        ankle = Vector((a.x, a.y, 0))
        sock(m, side, 0.112, 0.205, stripes=((0.180, "band"),))
        ring(m, ankle + Vector((0, 0, 0.158)) + out * 0.004, 0.054, 0.058, 0.0100, foot, "shoes", tone=0.8, n=24)
        # Brass nails all along the wood.
        for f, w, _ in LAST[1:-1]:
            for g in (-1, 1):
                p, o, blend = skin.on(middle(f) + across * (g * (w + 0.05)) + Vector((0, 0, 0.058)), 0.002)
                m.ball(p, (0.0052, 0.0052, 0.0030), blend, "metal", facing(o), sides=8, rows=4, ink=0.0014)
        crease(m, skin, [over_foot(middle, across, f, b) for f, b in ((0.46, 22), (0.56, 56), (0.58, 90), (0.56, 124), (0.46, 158))], 0.0026, "shoes", 0.58, 0.0016, 14, 1.0)
        stitches(m, skin, [over_foot(middle, across, f + 0.03, b) for f, b in ((0.46, 24), (0.56, 56), (0.58, 90), (0.56, 124), (0.46, 156))], "shoes", 1.6)
        crease(m, skin, [over_foot(middle, across, 0.80, 124), over_foot(middle, across, 0.88, 110), over_foot(middle, across, 0.92, 90)], 0.0070, "shoes", 1.4, 0.0014)


@part("shoes.cowboy")
def cowboy_boots(m):
    """Riding boots: a stacked heel, a dipped top and scrolls of thread."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.034, 1.02, "shoes", heel_=0.030, thread=1.6)
        hide, shin = shaft(m, side, out, [(0.075, .056), (0.130, .061), (0.190, .066), (0.250, .072), (0.305, .078)], slack=0.0025)
        # The top dips in front and behind.
        dip = lambda a: 0.020 * cos(2 * (a - atan2(across.y, across.x)))
        first = len(m.faces)
        m.loft([([down_leg(side, 0.312 + dz) + Vector((side * 0.004 + (0.077 + g) * cos(a), (0.077 + g) * sin(a), dip(a) * share)) for a in around(32)], shin) for dz, g, share in ((-0.030, 0.000, 0.0), (-0.026, 0.004, 0.2), (0.012, 0.005, 1.0), (0.016, 0.000, 1.0), (0.010, -0.010, 1.0), (-0.03, -0.012, 0.5))], "shoes", tone=[0.9, 1.06, 1.06, 0.9, 0.5, 0.4])
        binding(m, [down_leg(side, 0.327) + Vector((side * 0.004 + 0.079 * cos(a), 0.079 * sin(a), dip(a))) for a in around(32)], "trim", 0.0050, weights=shin, closed=True)
        for g in (-1, 1):
            pull = down_leg(side, 0.318) + across * (g * 0.083)
            m.box(pull, (0.0050, 0.012, 0.026), shin, "trim", facing((0, 0, 1)) @ Matrix(((across.x, out.x, 0), (across.y, out.y, 0), (0, 0, 1))), ink=0.0020)
            face = lambda x, z: down_leg(side, z) + out * 0.13 + across * (g * x)
            for x0, z0, lean in ((0.010, 0.170, 0.034), (0.018, 0.150, 0.050)):
                crease(m, hide, [face(x0, z0), face(x0 + lean, z0 + 0.045), face(x0 + lean * 0.5, z0 + 0.085), face(0.003, z0 + 0.120)], 0.0026, "trim", 1.0, 0.0020, 14, 0.8)
            crease(m, hide, [down_leg(side, z) + across * (g * 0.13) for z in (0.13, 0.21, 0.29)], 0.0020, "shoes", 0.6, 0.0014, 8, 1.0)
        for k in range(2):
            crease(m, skin, [over_foot(middle, across, f - 0.05 * k, b) for f, b in ((0.52, 26), (0.68, 62), (0.78, 90), (0.68, 118), (0.52, 154))], 0.0025, "trim", 1.0, 0.0020, 16, 0.9)
        crease(m, skin, [over_foot(middle, across, 0.84, 122), over_foot(middle, across, 0.90, 108), over_foot(middle, across, 0.94, 88)], 0.0060, "shoes", 1.4, 0.0014)


@part("shoes.tallboots")
def tallboots(m):
    """Boots to the knee with a cuff, and three straps up the side."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.036, 1.02, "shoes", heel_=0.026)
        hide, shin = shaft(m, side, out, [(0.075, .056), (0.130, .060), (0.200, .063), (0.280, .070), (0.370, .076), (0.450, .078)], faces=800)
        rows = ((0.016, -0.016), (0.018, 0.000), (0.012, 0.009), (-0.044, 0.018), (-0.048, 0.012), (-0.044, 0.0))
        m.loft([([down_leg(side, 0.452 + dz) + Vector((side * 0.004 + (0.078 + g) * cos(a), (0.078 + g) * sin(a), 0.010 * cos(2 * a) * (dz < 0))) for a in around(26)], shin) for dz, g in rows], "band", tone=[0.5, 1.1, 1.08, 1.0, 0.8, 0.5])
        o = 1 if across.x * side > 0 else -1
        for z, r in ((0.150, 0.066), (0.235, 0.071), (0.320, 0.078)):
            ring(m, down_leg(side, z) + Vector((side * 0.002, 0, 0)), r, r, 0.0045, shin, "leather", n=24, tall=0.0105, ink=0.0022)
            p = down_leg(side, z) + across * (o * (r + 0.007)) + out * 0.012
            turned_ = facing(across * o)
            frame = [p + turned_ @ Vector((0.0150 * bend(cos(t), 5), 0.0150 * bend(sin(t), 5), 0)) for t in around(12)]
            m.tube([*frame, frame[0]], [0.0036] * 13, shin, "metal", sides=6, ends=(False, False), ink=0.0016)
        crease(m, hide, [down_leg(side, z) + out * 0.13 for z in (0.10, 0.22, 0.32, 0.40)], 0.0020, "shoes", 0.6, 0.0014, 10, 1.0)
        for g in (-1, 1):
            crease(m, hide, [down_leg(side, 0.185) + out * 0.10 + across * (g * 0.07), down_leg(side, 0.172) + out * 0.14 + across * (g * 0.03), down_leg(side, 0.180) + out * 0.14 - across * (g * 0.01)], 0.0048, "shoes", 0.72)
        crease(m, skin, [over_foot(middle, across, 0.74 - 0.04 * abs(cos(radians(a))), a) for a in (12, 50, 90, 130, 168)], 0.0024, "shoes", 0.55, 0.0014, 12, 1.0)
        crease(m, skin, [over_foot(middle, across, 0.82, 120), over_foot(middle, across, 0.88, 106), over_foot(middle, across, 0.92, 86)], 0.0065, "shoes", 1.4, 0.0014)


@part("shoes.hikers")
def hikers(m):
    """Trail boots: a lugged sole, a rubber toe, a padded collar and bright laces."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.042, 1.10, "leather", heel_=0, thread=1.5)
        foot = only(name + "Foot")
        a = at(name + "Foot")
        ankle = Vector((a.x, a.y, 0))
        first = len(m.faces)
        m.tube([ankle + Vector((0, 0, z)) + out * d for z, d in ((0.085, 0.008), (0.130, 0.005), (0.170, 0.001), (0.200, -0.002))], [0.064, 0.063, 0.062, 0.064], foot, "shoes", ends=(True, False), sides=20)
        top = Cloth(m, first)
        for z, tall in ((0.204, 0.016), (0.178, 0.010)):
            ring(m, ankle + Vector((0, 0, z)) - out * 0.002, 0.062, 0.062, 0.015, foot, "band", n=24, tall=tall, ink=FINE, tone=0.95)
        sock(m, side, 0.200, 0.262, 0.045, 0.049, "white", ((0.236, "accent"),))
        laces(m, skin, middle, across, weigh, ((0.40, 24), (0.49, 25), (0.58, 25), (0.66, 24)), "accent", False, 0.0056)
        for g in (-1, 1):
            m.box(top.on(ankle + out * 0.10 + across * (g * 0.045) + Vector((0, 0, 0.150)), 0.004)[0], (0.008, 0.005, 0.006), foot, "metal", facing(out), ink=0.0014)
        eyes_ = [top.on(ankle + out * 0.12 + across * (g * 0.040) + Vector((0, 0, 0.150)), 0.008)[0] for g in (-1, 1)]
        m.tube([eyes_[0], (eyes_[0] + eyes_[1]) / 2 + out * 0.012, eyes_[1]], [0.0056] * 3, foot, "accent", sides=6, ink=0.0016)
        tie_bow(m, (eyes_[0] + eyes_[1]) / 2 + out * 0.018, across, Vector((0, 0, -1)), foot, "accent", 0.0052, 1.0)
        # The lugs.
        for f, w, _ in LAST[2:-2:1]:
            for g in (-1, 1):
                m.box(middle(f) + across * (g * (w + 0.006) * 1.10) + Vector((0, 0, 0.014)), (0.007, 0.011, 0.012), weigh, "sole", facing((0, 0, 1)) @ Matrix(((across.x, out.x, 0), (across.y, out.y, 0), (0, 0, 1))), tone=0.86, ink=0.0020)
        for g in (-1, 1):
            crease(m, skin, [over_foot(middle, across, f, 90 + g * b) for f, b in ((0.70, 30), (0.52, 40), (0.30, 58), (0.12, 80))], 0.0095, "shoes", 1.0, 0.0020, 10, 0.8)


@part("shoes.maryjanes")
def maryjanes(m):
    """Round-toed shoes with one buttoned strap, over frilled socks."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.028, 0.96, heel_=0.018, thread=None)
        foot, a = only(name + "Foot"), at(name + "Foot")
        # The foot of the sock, showing between the strap and the toe.
        first = len(m.faces)
        patch(m, skin, lambda u, v: over_foot(middle, across, mix(0.24, 0.66 - 0.05 * u * u, (v + 1) / 2), 90 + u * mix(58, 40, (v + 1) / 2)), "white", 1.0, 0.0030, 8, 6, 0)
        crease(m, skin, [over_foot(middle, across, f, b) for f, b in ((0.30, 28), (0.50, 40), (0.63, 60), (0.68, 90), (0.63, 120), (0.50, 140), (0.30, 152))], 0.0085, "shoes", 0.96, 0.0060, 24, 1.0)
        strap(m, middle, across, weigh, 0.42, 0.070, 0.116, "shoes")
        o = 1 if across.x * side > 0 else -1
        p = middle(0.42) + across * (o * 0.056) + Vector((0, 0, 0.114))
        m.ball(p, (0.0085, 0.0085, 0.0085), weigh, "metal", sides=9, rows=6, ink=0.0016)
        sock(m, side, 0.106, 0.180, 0.046, 0.050)
        shin = leg_weights(*leg(side))
        frill = lambda t, f: down_leg(side, 0.186 - 0.022 * f) + Vector(((0.054 + 0.014 * f + 0.006 * f * cos(12 * t)) * cos(t), (0.054 + 0.014 * f + 0.006 * f * cos(12 * t)) * sin(t), 0))
        m.loft([([frill(t, f) + Vector((0, 0, d)) for t in around(48)], shin) for f, d in ((0, 0), (0.5, 0.002), (1, 0), (1, -0.004), (0.2, -0.006))], "white", tone=[0.9, 1, 1.02, 0.8, 0.6], ink=0.0022)
        crease(m, skin, [over_foot(middle, across, 0.80, 124), over_foot(middle, across, 0.88, 110), over_foot(middle, across, 0.93, 90)], 0.0080, "shoes", 1.6, 0.0014)


# --- more hats --------------------------------------------------------------------------------

def round_brim(m, paint, e, reach, shape, n=64, edge=None, start=0.040, tone=None):
    """A stiff brim from the edge of a crown at elevation `e` out to `reach`; `shape(a, f)` raises or dips it."""
    base = hair_at(0, e, 0.0).z

    def brim(a, f, under=0.0):
        p = hair_at(degrees(a), e, mix(start, reach, f))
        p.z = base + 0.024 + shape(a, f) + under
        return p
    fs = [i / 8 for i in range(9)]
    first = len(m.faces)
    m.loft([*[([brim(a, f) for a in around(n)], H) for f in fs], *[([brim(a, f, -0.011) for a in around(n)], H) for f in (1.0, 0.7, 0.35, 0.0)]], paint, tone=[tone or (0.80 if i == 0 else 1.0) for i in range(9)] + [0.66] * 4)
    felt = Cloth(m, first)
    if edge:
        binding(m, [brim(a, 1.0, -0.005) for a in around(n)], edge, 0.0068, 1.0, lambda p: H, True)
    return brim, felt


def hat_band(m, e, lift, paint="band", tall=0.026, up=0.012, buckle=None):
    """A ribbon round the foot of a crown."""
    first = len(m.faces)
    m.loft([([hair_at(degrees(a), e, lift + g) + Vector((0, 0, dz + up)) for a in around(48)], H) for dz, g in ((-tall - 0.002, 0.000), (-tall, 0.011), (tall, 0.007), (tall + 0.002, -0.010))], paint, ink=FINE)
    tape = Cloth(m, first)
    if buckle:
        p, out, _ = tape.on(hair_at(0, e, lift + 0.005) + Vector((0, -0.05, up)), 0.004)
        turned_ = facing(out)
        frame = [p + turned_ @ Vector(((tall + 0.006) * 0.95 * bend(cos(t), 6), (tall + 0.006) * bend(sin(t), 6), 0)) for t in around(20)]
        m.tube([*frame, frame[0]], [0.0058] * 21, H, buckle, sides=7, ends=(False, False), ink=0.0022)
        m.box(p + out * 0.002, (0.0036, tall, 0.0030), H, buckle, turned_, ink=0.0016)
    return tape


@part("hat.cowboy")
def cowboy(m):
    """A felt stetson: a pinched crown and a brim rolled up at the sides."""
    def pinch(a, f):
        return -0.042 * smooth((f - 0.48) / 0.34) * abs(sin(a)) ** 1.5 * (cos(a) * 0.35 + 0.8) - 0.026 * smooth((f - 0.72) / 0.25) * (1 - abs(sin(a)))
    line, cloth = crown(m, "hat", 24, 24, 24, 0.052, 0.082, shape=pinch, rings=20)
    round_brim(m, "hat", 24, 0.205, lambda a, f: 0.006 - 0.022 * f + 0.110 * f ** 2.2 * abs(sin(a)) ** 2.4 - 0.030 * f * f * abs(cos(a)) ** 3, 72, "trim")
    tape = hat_band(m, 26, 0.056, "band", 0.017, 0.014)
    for a in range(-160, 200, 40):
        p, out, _ = tape.on(hair_at(a, 26, 0.060) + Vector((0.05 * sin(radians(a)), -0.05 * cos(radians(a)), 0.014)), 0.002)
        m.ball(p, (0.0105, 0.0105, 0.0040), H, "metal", facing(out), sides=10, rows=4, ink=0.0016)
    for g in (-1, 1):
        crease(m, cloth, [over_hat(g * a, e, 0.14, 0.06) for a, e in ((26, 40), (34, 56), (52, 68))], 0.0056, "hat", 0.76)


@part("hat.witch")
def witch(m):
    """A tall crooked point over a drooping brim, buckled, with a sprig tucked in."""
    round_brim(m, "hat", 24, 0.235, lambda a, f: 0.010 - 0.040 * f ** 1.4 + 0.020 * f * sin(2 * a + 0.7) + 0.010 * f * sin(5 * a), 80, "band")
    base = [hair_at(degrees(a), 24, 0.062) for a in around(48)]
    low = sum(base, Vector()) / 48
    spine = curve([low, low + Vector((0, 0.004, 0.120)), low + Vector((0.004, 0.022, 0.250)), low + Vector((0.030, 0.070, 0.350)), low + Vector((0.085, 0.130, 0.385))], 20)
    rings = []
    for i, c in enumerate(spine):
        f = i / 20
        along = (spine[min(i + 1, 20)] - spine[max(i - 1, 0)]).normalized()
        lean = facing(along) if i else Matrix.Identity(3)
        # Full at the foot, to clear the hair.
        size = max(1 - max((f - 0.12) / 0.88, 0) ** 1.05, 0.035) * (1 + 0.040 * sin(f * 26) * smooth((f - 0.25) / 0.3))
        rings.append(([c + lean @ ((p - low) * size) for p in base], H))
    first = len(m.faces)
    m.loft(rings, "hat", ends=(False, True))
    cone = Cloth(m, first)
    for z, a, b in ((0.200, -60, 20), (0.255, 10, 80), (0.300, -80, -10), (0.215, 120, 200)):
        crease(m, cone, [low + Vector((0.2 * sin(radians(q)), -0.2 * cos(radians(q)), z + d)) for q, d in ((a, 0), ((a + b) / 2, -0.012), (b, 0.006))], 0.0070, "hat", 0.70)
    hat_band(m, 27, 0.066, "band", 0.024, 0.014, "metal")
    spot_ = hair_at(48, 31, 0.092)
    out = (spot_ - SKULL).normalized()
    hemp_leaf(m, spot_, out, Vector((0.35, 0, 1)), 0.088)
    bud(m, spot_ + out * 0.008 - Vector((0, 0, 0.010)), out + Vector((0, 0, 0.5)), 0.036, H)


@part("hat.tophat")
def tophat(m):
    """Silk, tall and a little waisted, with a curled brim and a card in the ribbon."""
    base = [hair_at(degrees(a), 25, 0.050) for a in around(52)]
    low = sum(base, Vector()) / 52
    first = len(m.faces)
    m.loft([([low + (p - low) * s + Vector((0, 0, z)) for p in base], H) for z, s in ((0, 1.0), (0.05, 0.965), (0.12, 0.950), (0.18, 0.975), (0.225, 1.02), (0.236, 1.01), (0.240, 0.96), (0.236, 0.5), (0.236, 0.05))], "hat", ends=(False, True), tone=[0.9, 1, 1, 1, 1, 1.15, 1.05, 0.95, 0.95])
    silk = Cloth(m, first)
    round_brim(m, "hat", 25, 0.150, lambda a, f: -0.006 * f + 0.046 * f ** 2 * abs(sin(a)) ** 2 - 0.016 * f * f * abs(cos(a)) ** 3, 64, "trim")
    hat_band(m, 27, 0.046, "band", 0.022, 0.012)
    for a, w in ((-34, 0.0120), (-26, 0.0045)):
        crease(m, silk, [low + Vector((0.4 * sin(radians(a)), -0.4 * cos(radians(a)), z)) for z in (0.075, 0.13, 0.20)], w, "hat", 1.7, 0.0016, 8, 0.4)
    p = hair_at(44, 30, 0.062) + Vector((0, 0, 0.026))
    out = (Vector((p.x, p.y - 0.066, 0))).normalized()
    m.box(p, (0.022, 0.034, 0.0022), H, "white", facing(out) @ Matrix.Rotation(radians(8), 3, "Z"), soft=0.2, ink=0.0020)
    leaf(m, p + out * 0.004 - Vector((0, 0, 0.014)), out, Vector((0.1, 0, 1)), 0.032, 0.010, "band")


@part("hat.toque")
def toque(m):
    """A cook's tall cap: a stiff band and a pleated puff."""
    base = [hair_at(degrees(a), 23, 0.046) for a in around(96)]
    low = sum(base, Vector()) / 96
    m.loft([([low + (p - low) * s + Vector((0, 0, z)) for p in base], H) for z, s in ((-0.010, 0.94), (-0.010, 1.0), (0.105, 1.0), (0.105, 0.94))], "hat", ink=INK)
    m.loft([([low + (p - low) * s + Vector((0, 0, z)) for p in base], H) for z, s in ((0.004, 1.0), (0.004, 1.015), (0.016, 1.015), (0.016, 1.0))], "band", ink=0)

    def puff(k, a, s, z, deep):
        r = s * (1 + deep * cos(12 * a))
        slump = 0.020 * sin(a + 0.6) * smooth((z - 0.1) / 0.1)
        return low + (base[k] - low) * r + Vector((0.012 * smooth((z - 0.1) / 0.12), 0.010, z - slump))
    rows = ((0.96, 0.098, 0.0), (1.02, 0.115, 0.030), (1.16, 0.145, 0.045), (1.27, 0.180, 0.050), (1.27, 0.215, 0.048), (1.13, 0.246, 0.050), (0.86, 0.264, 0.060), (0.50, 0.268, 0.080), (0.16, 0.262, 0.05), (0.03, 0.262, 0.0))
    m.loft([([puff(k, a, *row) for k, a in enumerate(around(96))], H) for row in rows], "hat", ends=(False, True), tone=[lambda p: 0.88 + 0.12 * cos(12 * atan2(p.x, 0.066 - p.y))] * 10)


@part("hat.kasa")
def kasa(m):
    """A field hat of split bamboo, tied under the chin."""
    peak, reach = SKULL + Vector((0, 0, 0.392)), 0.415

    def cone(a, f, under=0.0):
        z = -0.300 * f ** 1.12 + under
        return peak + Vector((sin(a) * reach * f, -cos(a) * reach * f * 0.98, z + 0.0016 * cos(f * 120)))
    n = 72
    weave = lambda p: 0.97 + 0.06 * cos(atan2(p.x, 0.066 - p.y) * 36)
    fs = [0.03, *(i / 18 for i in range(1, 19))]
    first = len(m.faces)
    m.loft([*[([cone(a, f) for a in around(n)], H) for f in reversed(fs)], ], "hat", ends=(False, True), tone=[(lambda p, i=i: weave(p) * (0.88 if i % 3 == 0 else 1.0)) for i in range(19)])
    m.loft([([cone(a, f, -0.012) for a in around(n)], H) for f in (1.0, 0.7, 0.4, 0.05)], "hat", tone=0.62, ink=0)
    straw_ = Cloth(m, first)
    binding(m, [cone(a, 1.0, -0.006) for a in around(n)], "band", 0.0090, 1.0, lambda p: H, True)
    for f in (0.34, 0.66):
        binding(m, [cone(a, f, 0.002) for a in around(48)], "band", 0.0040, 1.0, lambda p: H, True)
    m.ball(peak + Vector((0, 0, -0.004)), (0.024, 0.024, 0.016), H, "band", ink=FINE)
    # The cords, past the cheeks to a knot under the chin.
    chin = Vector((0, -0.072, 1.476))
    for side, _ in SIDES:
        line = curve([Vector((side * 0.252, 0.020, 1.800)), Vector((side * 0.244, 0.006, 1.660)), Vector((side * 0.196, -0.016, 1.560)), Vector((side * 0.100, -0.056, 1.494)), chin], 14)
        m.tube(line, [0.0056] * 15, H, "band", sides=7, ink=0.0022)
        m.tube([chin, chin + Vector((side * 0.014, -0.010, -0.030)), chin + Vector((side * 0.020, -0.008, -0.060))], [0.0056, 0.0056, 0.0070], H, "band", sides=7, ink=0.0020)
    m.ball(chin, 0.0110, H, "band", sides=9, rows=6, ink=0.0022)


@part("hat.headband")
def headband(m):
    """A woven band low on the brow, knotted behind, a leaf at the front; it goes with any hair."""
    line = lambda a: mix(25, -4, smooth(turn(a) / pi))
    first = len(m.faces)
    m.loft([([hair_at(degrees(a), line(a), 0.086 + g) + Vector((0, 0, dz)) for a in around(64)], H) for dz, g in ((-0.022, -0.012), (-0.020, 0.008), (0.020, 0.006), (0.022, -0.012))], "band", ink=FINE)
    tape = Cloth(m, first)
    for k in range(24):
        a = 15 * k
        if turn(radians(a)) < 0.3:
            continue
        place = lambda u, v: hair_at(a + 4.6 * u, line(radians(a)), 0.096) + Vector((0, 0, 0.013 * v * (1 - abs(u))))
        patch(m, tape, place, "white" if k % 2 else "trim", 1.0, 0.0026, 4, 4, 0)
    p, out, _ = tape.on(hair_at(0, line(0), 0.092) + Vector((0, -0.05, 0)), 0.006)
    m.ball(p, (0.032, 0.032, 0.006), H, "metal", facing(out), sides=18, rows=5, ink=0.0022)
    hemp_leaf(m, p + out * 0.007 - Vector((0, 0, 0.011)), out, Vector((0, 0, 1)), 0.042)
    knot = hair_at(180, line(pi), 0.094)
    m.ball(knot, (0.022, 0.017, 0.020), H, "band", ink=FINE)
    for side, _ in SIDES:
        m.tube(curve([knot, knot + Vector((side * 0.024, 0.022, -0.050)), knot + Vector((side * 0.038, 0.020, -0.120)), knot + Vector((side * 0.052, 0.026, -0.180))], 7), [(w, 0.005) for w in (0.010, 0.016, 0.019, 0.020, 0.020, 0.019, 0.017, 0.008)], H, "band", sides=8, ink=FINE, tone=0.94)


@part("hat.leafcap")
def leafcap(m):
    """The cap, with a stitched hemp leaf for its badge."""
    baseball(m, True)


@part("hat.leafbucket")
def leafbucket(m):
    """The bucket hat, printed all over with hemp leaves."""
    bucket(m, True)


@part("hat.leafcrown")
def leafcrown(m):
    """A harvest crown of hemp leaves and flowers on a twisted vine; it goes with any hair."""
    spot_ = lambda a, lift=0.074: hair_at(a, 36 - 9 * cos(radians(a)), lift)
    for g in (0, pi):
        vine = [spot_(a, 0.070 + 0.006 * cos(radians(a) * 14 + g)) + Vector((0, 0, 0.006 * sin(radians(a) * 14 + g))) for a in range(0, 360, 6)]
        m.tube([*vine, vine[0]], [0.0058] * 61, H, "wood", sides=5, ends=(False, False), ink=0.0022, tone=0.86)
    for i, a in enumerate(range(0, 360, 30)):
        p = spot_(a, 0.080)
        out = (p - SKULL).normalized()
        along = (spot_(a + 6) - spot_(a - 6)).normalized()
        big = 1.0 if a in (0, 60, 300) else 0.86
        if i % 2 == 0:
            hemp_leaf(m, p - Vector((0, 0, 0.012)), out + Vector((0, 0, 0.25)), Vector((0, 0, 1)) + along * (0.25 * (-1) ** (i // 2)) + out * 0.25, 0.098 * big, "hemp", None, 0.92 + 0.10 * (i % 4 == 0), 7)
        else:
            bud(m, p - out * 0.006, out + Vector((0, 0, 0.45)), 0.044, H)
            for g in (-1, 1):
                leaf(m, p, out, along * g + Vector((0, 0, -0.3)), 0.050, 0.012, "hemp", None, 0.86)


@part("hat.slouch")
def slouch(m):
    """A long knitted cap in broad stripes, its end fallen back."""
    n = 72
    first = len(m.faces)
    back = lambda a, f: 0.095 * sin(pi * min(f * 1.1, 1)) ** 1.2 * smooth((1.2 - cos(a)) / 1.8)
    line, cloth = crown(m, "hat", 24, 10, -14, 0.042, 0.030, n=n, rings=24, shape=lambda a, f: 0.0040 * cos(a * 18) * (1 - f * f) + 0.012 * sin(pi * f) + back(a, f),
                        tone=lambda p: 0.93 + 0.09 * cos(atan2(p.x, 0.066 - p.y) * 18))
    for row in range(24):
        paint = ("hat", "band", "accent", "trim")[(row // 3) % 4]
        for k in range(n):
            m.paints[first + row * n + k] = paint
    fold = []
    for low, grow in ((-0.026, 0.000), (-0.030, 0.012), (-0.020, 0.022), (0.004, 0.025), (0.026, 0.022), (0.034, 0.012), (0.032, 0.002)):
        fold.append(([hair_at(degrees(a), line(a), 0.040 + grow + 0.0030 * cos(k * pi) * (grow > 0.01)) + Vector((0, 0, low + 0.004)) for k, a in enumerate(around(96))], H))
    m.loft(fold, "hat", tone=[0.6, 0.84, *[lambda p: 0.93 + 0.08 * cos(atan2(p.x, 0.066 - p.y) * 48)] * 4, 0.6])


# --- more for the face ------------------------------------------------------------------------

@part("face.rounds")
def rounds(m):
    """Small round tinted glasses."""
    spectacles(m, 0.052, 0.052, "band", "metal", 2.0, 0.0048)


@part("face.monocle")
def monocle(m):
    """One gold glass on a chain."""
    middle = Vector((EYE[0], EYE[1]))
    rim = [on_face(middle.x + 0.058 * cos(a), middle.y + 0.060 * sin(a), 0) for a in around(32)]
    depth = min(p.y for p in rim) - 0.014
    rim = [Vector((p.x, mix(p.y - 0.014, depth, 0.7), p.z)) for p in rim]
    m.tube([*rim, rim[0]], [0.0062] * 33, H, "metal", sides=8, ends=(False, False), ink=0.0022)
    center = sum(rim, Vector()) / 32 + Vector((0, -0.004, 0))
    for x, w in ((-0.032, 0.0060), (-0.019, 0.0028)):
        m.add([center + Vector((x + dx, 0, dz)) for dx, dz in ((0.018, 0.046), (0.018 + w, 0.046), (w, 0.022), (0, 0.022))], [(0, 1, 2, 3)], H, "glint", 1.0, 0)
    start = rim[29]
    m.tube(curve([start, on_face(0.166, 1.560, 0.020), on_face(0.120, 1.510, 0.026), Vector((0.090, -0.120, 1.420)), Vector((0.060, -0.112, 1.330))], 12), [0.0028] * 13, H, "metal", sides=6, ink=0.0014)


# --- more things to carry ---------------------------------------------------------------------

def grip(side):
    """The middle of a closed hand, and the weights of what it holds."""
    name = "Left" if side > 0 else "Right"
    return (at(name + "HandMiddle1") + at(name + "HandMiddle3")) / 2, only(name + "Hand")


@part("extra.leafchain")
def leafchain(m):
    """A gold hemp leaf on a beaded cord."""
    line = curve([Vector((0, 0.128, 1.462)), Vector((0.074, 0.110, 1.462)), Vector((0.098, 0.046, 1.450)), oval(TORSO, 1.392, radians(34), 0.040), oval(TORSO, 1.335, radians(17), 0.040), oval(TORSO, 1.300, 0, 0.040)], 20)
    whole = [*line, *(Vector((-p.x, p.y, p.z)) for p in reversed(line[1:-1]))]
    m.tube([*whole, whole[0]], [0.0036] * (len(whole) + 1), [torso_weights(p) for p in [*whole, whole[0]]], "leather", sides=6, ends=(False, False), ink=0.0018)
    for i, p in enumerate(whole):
        if p.y < 0.03 and i % 2 == 0:
            m.ball(p, 0.0072, torso_weights, ("wood", "band", "white")[i // 2 % 3], sides=8, rows=5, ink=0.0016)
    p = oval(TORSO, 1.268, 0, 0.044)
    m.ball(p + Vector((0, 0.004, 0.024)), 0.0062, torso_weights, "metal", sides=8, rows=5, ink=0.0014)
    hemp_leaf(m, p - Vector((0, 0, 0.006)), Vector((0, -1, 0.05)), Vector((0, 0, 1)), 0.046, "metal", only("Spine2"))


@part("extra.toolbelt")
def toolbelt(m):
    """A gardener's belt: two pouches with shears, a trowel and twine, and a cutting."""
    hips = only("Hips")
    z0 = 0.968
    first = len(m.faces)
    m.loft([([oval(HIPS, z0 + dz + 0.012 * cos(a), a, 0.028 + g) for a in around(36)], hips) for dz, g in ((-0.019, -0.006), (-0.017, 0.006), (0.017, 0.006), (0.019, -0.006))], "leather", ink=FINE, tone=1.1)
    front = oval(HIPS, z0 + 0.012, 0, 0.040)
    frame = [front + Vector((0.024 * bend(cos(a), 5), -0.002, 0.023 * bend(sin(a), 5))) for a in around(18)]
    m.tube([*frame, frame[0]], [0.0050] * 19, hips, "metal", sides=7, ends=(False, False), ink=0.0022)
    for side, _ in SIDES:
        a = side * radians(66)
        mid = oval(HIPS, 0.905, a, 0.066)
        out = Vector((mid.x, mid.y - 0.027, 0)).normalized()
        across = Vector((-out.y, out.x, 0))
        spin = Matrix(((across.x, out.x, 0), (across.y, out.y, 0), (0, 0, 1)))
        place = lambda x, y, z: mid + spin @ Vector((x, y, z))
        rings = [([place(0.058 * s * bend(cos(t), 3.4), 0.026 * d * bend(sin(t), 3.4), z) for t in around(26)], hips) for z, s, d in ((-0.066, 0.80, 0.8), (-0.060, 0.90, 0.95), (0.0, 1.0, 1.05), (0.052, 1.04, 1.08), (0.056, 1.0, 1.0), (0.040, 0.9, 0.8))]
        first = len(m.faces)
        m.loft(rings, "leather", ends=(True, True), tone=[0.86, 0.95, 1.06, 1.12, 0.8, 0.45])
        bag = Cloth(m, first)
        stitches(m, bag, [place(x, 0.08, z) for x, z in ((-0.046, 0.036), (-0.044, -0.030), (-0.024, -0.052), (0.024, -0.052), (0.044, -0.030), (0.046, 0.036))], "leather", 2.0, 0.012, 0.0016)
        if side > 0:
            # Shears, handles up, and a ball of twine.
            for g in (-1, 1):
                loop = [place(g * 0.013 + g * 0.012 * cos(t) - 0.018, 0.004, 0.098 + 0.026 * sin(t)) for t in around(14)]
                m.tube([*loop, loop[0]], [0.0052] * 15, hips, "band", sides=7, ends=(False, False), ink=0.0022)
            m.tube([place(-0.018, 0.004, 0.030), place(-0.018, 0.004, 0.076)], [0.0105, 0.0085], hips, "metal", sides=8, ink=0.0020)
            m.ball(place(0.026, 0.0, 0.062), 0.024, hips, "lace", sides=12, rows=8, ink=FINE)
            for t in (-0.5, 0.0, 0.5):
                ring(m, place(0.026, 0.0, 0.062), 0.0245, 0.0245, 0.0022, hips, "lace", Matrix.Rotation(1.1 + t, 3, "X") @ Matrix.Rotation(t, 3, "Y"), n=14, ink=0, tone=0.72)
        else:
            m.tube([place(0.020, 0.002, z) for z in (0.030, 0.062, 0.068, 0.104, 0.112)], [0.0060, 0.0062, 0.0105, 0.0120, 0.0070], hips, "wood", sides=9, ink=0.0022)
            hemp_leaf(m, place(-0.020, 0.004, 0.066), out * 0.9 + Vector((0, 0, 0.3)), Vector((0, 0, 1)) - across * 0.25, 0.060, "hemp", hips, 1.0, 5)
            hemp_leaf(m, place(-0.006, -0.010, 0.060), out * 0.9 + Vector((0, 0, 0.4)), Vector((0, 0, 1)) + across * 0.35, 0.050, "hemp", hips, 0.86, 5)


def bigger(m, first, about, size, move=(0, 0, 0)):
    """Draws what was added since vertex `first` larger about a point, then moves it."""
    for i in range(first, len(m.verts)):
        m.verts[i] = about + (m.verts[i] - about) * size + Vector(move)


def held_bigger(m, first, hold, size, side):
    """The same for something carried: it hangs from the same fist, a little further out to clear the leg."""
    for i in range(first, len(m.verts)):
        off = m.verts[i] - hold
        m.verts[i] = hold + off * size + Vector((side * 0.03 * min(1, -off.z / 0.06) if off.z < 0 else 0, 0, 0))


@part("extra.basket")
def basket(m):
    """A woven trug in the left hand, heaped with the hemp harvest."""
    hold, hand_ = grip(1)
    start = len(m.verts)
    c = hold + Vector((0.052, -0.004, -0.196))
    place = lambda a, z, s=1.0: c + Vector((0.078 * s * bend(cos(a), 2.6), 0.112 * s * bend(sin(a), 2.6), z))
    n, rows = 60, 9
    first = len(m.faces)
    weave = lambda i: (lambda p: 0.96 + 0.10 * cos(atan2(p.y - c.y, p.x - c.x) * 15 + i * pi))
    m.loft([([place(a, 0.092 * i / rows, 0.80 + 0.20 * (i / rows) ** 0.8 + 0.020 * cos(a * 15 + i * pi)) for a in around(n)], hand_) for i in range(rows + 1)], "wood", ends=(True, False), tone=[weave(i) for i in range(rows + 1)])
    for g in (0, pi):
        m.tube([*(place(a, 0.094 + 0.004 * sin(a * 12 + g), 1.0 + 0.030 * cos(a * 12 + g)) for a in around(72)), place(0, 0.094 + 0.004 * sin(g), 1.0 + 0.030 * cos(g))], [0.0064] * 73, hand_, "wood", sides=5, ends=(False, False), ink=0.0022, tone=1.12 if g else 0.88)
    arch = curve([place(pi / 2, 0.06), place(pi / 2, 0.125) + Vector((-0.012, -0.010, 0)), hold + Vector((0.002, 0.045, 0.002)), hold + Vector((0.0, 0, 0.008)), hold + Vector((0.002, -0.045, 0.002)), place(-pi / 2, 0.125) + Vector((-0.012, 0.010, 0)), place(-pi / 2, 0.06)], 22)
    m.tube(arch, [0.0086] * 23, hand_, "wood", sides=8, ink=FINE, tone=[0.92 + 0.12 * (i % 2) for i in range(23)])
    m.ball(c + Vector((0, 0, 0.078)), (0.066, 0.098, 0.026), hand_, "hemp", sides=14, rows=6, tone=0.6, ink=0)
    for x, y, lean, s in ((-0.022, -0.062, (-0.3, -0.5), 0.050), (0.026, -0.030, (0.5, -0.2), 0.054), (-0.020, 0.012, (-0.4, 0.1), 0.056), (0.030, 0.044, (0.5, 0.3), 0.052), (-0.018, 0.074, (-0.3, 0.6), 0.048)):
        bud(m, c + Vector((x, y, 0.080)), Vector((*lean, 1)), s, hand_)
    for a, s in ((-1.9, 0.074), (-0.5, 0.080), (0.7, 0.078), (1.9, 0.074), (3.0, 0.070)):
        way = Vector((cos(a), sin(a), 0.45))
        hemp_leaf(m, place(a, 0.092, 0.72), Vector((-0.45 * cos(a), -0.45 * sin(a), 1)), way, s, "hemp", hand_, 1.0, 5)
    held_bigger(m, start, hold, 1.5, 1)


@part("extra.lantern")
def lantern(m):
    """A brass storm lantern in the left hand, lit."""
    hold, hand_ = grip(1)
    first = len(m.verts)
    c = hold + Vector((0.026, -0.004, -0.175))
    up = lambda z: c + Vector((0, 0, z))
    m.tube([up(z) for z in (-0.012, -0.008, 0.012, 0.022, 0.026)], [0.044, 0.050, 0.050, 0.038, 0.030], hand_, "metal", sides=18, ink=FINE, tone=0.92)
    m.tube([up(z) for z in (0.024, 0.036, 0.060, 0.084, 0.096)], [0.032, 0.043, 0.046, 0.040, 0.030], hand_, "flame", sides=18, ink=0.0022)
    m.tube([up(z) for z in (0.030, 0.050, 0.076, 0.094)], [(0.015, 0.047), (0.018, 0.0485), (0.012, 0.0475), (0.001, 0.034)], hand_, "white", sides=18, ink=0)
    m.tube([up(z) for z in (0.094, 0.098, 0.110, 0.124, 0.130)], [0.034, 0.047, 0.041, 0.020, 0.010], hand_, "metal", sides=18, ink=FINE)
    for k in range(4):
        a = pi / 4 + k * pi / 2
        o = Vector((cos(a), sin(a), 0))
        m.tube([up(0.014) + o * 0.048, up(0.060) + o * 0.0535, up(0.102) + o * 0.046], [0.0034] * 3, hand_, "metal", sides=6, ink=0.0018)
    for z, r in ((0.045, 0.0475), (0.078, 0.0445)):
        ring(m, up(z), r, r, 0.0026, hand_, "metal", n=20, ink=0.0014)
    bail = curve([up(0.108) + Vector((0, -0.045, 0)), up(0.140) + Vector((-0.010, -0.046, 0)), hold + Vector((0, -0.020, 0.003)), hold + Vector((0, 0.020, 0.003)), up(0.140) + Vector((-0.010, 0.046, 0)), up(0.108) + Vector((0, 0.045, 0))], 18)
    m.tube(bail, [0.0040] * 19, hand_, "metal", sides=6, ink=0.0020)
    held_bigger(m, first, hold, 2, 1)


@part("extra.can")
def can(m):
    """A tin watering can in the right hand."""
    hold, hand_ = grip(-1)
    start = len(m.verts)
    c = hold + Vector((-0.050, -0.010, -0.190))
    up = lambda z, y=0.0: c + Vector((0, y, z))
    first = len(m.faces)
    m.tube([up(z) for z in (0.0, 0.004, 0.050, 0.100, 0.104)], [0.060, 0.066, 0.063, 0.060, 0.052], hand_, "accent", sides=22)
    body_ = Cloth(m, first)
    for z in (0.012, 0.092):
        ring(m, up(z), 0.064, 0.064, 0.0044, hand_, "accent", n=24, tone=1.2, ink=0.0020)
    hemp_print(m, body_, lambda x, y: up(0.044 + y) + Vector((-0.12 * cos(x / 0.063), 0.12 * sin(x / 0.063), 0)), 0.034, "white", vein=0)
    # The top is half covered; the spout runs up to its rose.
    m.tube([up(0.102), up(0.108)], [0.050, 0.044], hand_, "accent", sides=18, tone=0.55, ink=0)
    spout = curve([up(0.024, -0.056), up(0.050, -0.100), up(0.098, -0.138), up(0.128, -0.158)], 8)
    m.tube(spout, [mix(0.0150, 0.0095, i / 8) for i in range(9)], hand_, "accent", sides=10, ink=FINE)
    tip = spout[-1]
    way = (spout[-1] - spout[-2]).normalized()
    m.tube([tip - way * 0.004, tip + way * 0.018, tip + way * 0.022], [0.0100, 0.0240, 0.0200], hand_, "metal", sides=14, ink=FINE)
    m.tube(curve([up(0.030, 0.060), up(0.060, 0.100), up(0.140, 0.092), hold + Vector((0, 0.030, 0.006)), hold + Vector((0, -0.028, 0.004)), up(0.140, -0.052), up(0.100, -0.050)], 20), [0.0072] * 21, hand_, "accent", sides=8, ink=FINE, tone=0.9)
    held_bigger(m, start, hold, 1.6, -1)


@part("extra.budjar")
def budjar(m):
    """A labelled glass jar of cured flower, carried by its wire."""
    hold, hand_ = grip(-1)
    start = len(m.verts)
    c = hold + Vector((-0.024, -0.004, -0.178))
    up = lambda z: c + Vector((0, 0, z))
    first = len(m.faces)
    m.tube([up(z) for z in (0.0, 0.004, 0.020, 0.086, 0.104, 0.112)], [0.044, 0.051, 0.054, 0.054, 0.046, 0.040], hand_, "glass", sides=22)
    pane = Cloth(m, first)
    rnd = random.Random(7)
    for row in range(3):
        for k in range(9):
            a = (k + 0.5 * (row % 2)) * 2 * pi / 9
            p, out, _ = pane.on(up(0.018 + 0.021 * row) + Vector((0.09 * cos(a), 0.09 * sin(a), 0)), -0.004)
            m.ball(p, (0.0190, 0.0150, 0.0065), hand_, "bud" if (k + row) % 3 else "hemp", facing(out), sides=9, rows=5, ink=0.0012, tone=rnd.uniform(0.86, 1.06))
    patch(m, pane, lambda u, v: up(0.042 + 0.024 * v) + Vector((-0.10 * cos(u * 0.62), -0.10 * sin(u * 0.62), 0)), "white", 1.0, 0.0060, 6, 3, 0.0020)
    hemp_print(m, pane, lambda x, y: up(0.036 + y) + Vector((-0.10 * cos(x / 0.055), 0.10 * sin(x / 0.055), 0)), 0.027, "hemp", lift=0.0085, vein=0)
    for a in (2.2, 0.4, -1.4):
        crease(m, pane, [up(z) + Vector((0.1 * cos(a), 0.1 * sin(a), 0)) for z in (0.082, 0.092, 0.099)], 0.0060, "glint", 1.0, 0.0030, 4, 0.5)
    m.tube([up(z) for z in (0.110, 0.112, 0.128, 0.132)], [0.040, 0.046, 0.046, 0.040], hand_, "metal", sides=22, ink=FINE)
    bail = curve([up(0.116) + Vector((0, -0.046, 0)), up(0.146) + Vector((0.008, -0.040, 0)), hold + Vector((0, -0.016, 0.003)), hold + Vector((0, 0.016, 0.003)), up(0.146) + Vector((0.008, 0.040, 0)), up(0.116) + Vector((0, 0.046, 0))], 16)
    m.tube(bail, [0.0036] * 17, hand_, "metal", sides=6, ink=0.0018)
    held_bigger(m, start, hold, 1.6, -1)


@part("extra.guitar")
def guitar(m):
    """An old guitar slung across the back, its neck over the left shoulder."""
    chest = both("Spine1", "Spine2")
    c = oval(TORSO, 1.165, pi, 0.092)
    start, size, back = len(m.verts), 1.6, Vector((0, 0.034, 0))
    tilt = Matrix.Rotation(radians(50), 3, "Y")
    place = lambda x, y, z: c + tilt @ Vector((x, y, z))
    half = lambda s: max(1 - (abs(s) / 0.158) ** 3.2, 0) ** 0.5 * (0.094 - 0.15 * s - 0.024 * 2.718 ** (-((s - 0.028) / 0.034) ** 2))
    run = [0.158 * sin(pi * (i / 18 - 0.5)) for i in range(19)]
    outline = [(half(s), s) for s in run] + [(-half(s), s) for s in reversed(run[1:-1])]
    for rows, paint, tone in ((((-0.030, 0.96), (-0.026, 1.0), (0.026, 1.0), (0.029, 0.985)), "wood", 0.84), (((0.026, 0.955), (0.031, 0.955), (0.032, 0.94)), "wood", 1.28)):
        m.loft([([place(x * s, y, z * s) for x, z in outline], chest) for y, s in rows], paint, ends=(True, True), tone=tone, ink=INK if tone < 1 else 0)
    m.ball(place(0, 0.032, 0.030), (0.034, 0.0030, 0.034), chest, "band", tilt, sides=18, rows=3, ink=0)
    m.ball(place(0, 0.034, 0.030), (0.026, 0.0030, 0.026), chest, "pupil", tilt, sides=18, rows=3, ink=0)
    m.box(place(0, 0.036, -0.075), (0.034, 0.006, 0.009), chest, "leather", tilt, ink=0.0020)
    m.box(place(0, 0.030, 0.240), (0.0165, 0.0095, 0.150), chest, "leather", tilt, ink=FINE)
    for k in range(5):
        m.box(place(0, 0.040, 0.165 + 0.042 * k), (0.0165, 0.0012, 0.0018), chest, "metal", tilt, ink=0)
    m.box(place(0, 0.026, 0.420), (0.026, 0.0085, 0.036), chest, "wood", tilt, ink=FINE, tone=0.9)
    for g in (-1, 1):
        for z in (0.402, 0.422, 0.442):
            m.ball(place(g * 0.034, 0.026, z), (0.0095, 0.0060, 0.0060), chest, "metal", tilt, sides=8, rows=5, ink=0.0016)
    for x in (-0.009, -0.003, 0.003, 0.009):
        m.tube([place(x, 0.043, -0.072), place(x, 0.043, 0.39)], [0.0013] * 2, chest, "white", sides=4, ink=0)
    bigger(m, start, c, size, back)
    end = lambda z: c + tilt @ Vector((0, -0.010, z)) * size + back
    hip = oval(TORSO, 1.045, radians(-105), 0.050)
    shoulder_strap(m, taut(hip, 1, False), "band", 0.0170)
    shoulder_strap(m, [Vector((0.094, 0.046, 1.484)), Vector((0.104, 0.100, 1.450)), end(0.150)], "band", 0.0170)
    shoulder_strap(m, [hip, oval(TORSO, 1.052, radians(-135), 0.056), end(-0.150)], "band", 0.0170)


@part("extra.planter")
def planter(m):
    """A wooden pack frame with a potted hemp plant in it."""
    chest = both("Spine1", "Spine2")
    c = oval(TORSO, 1.130, pi, 0.115)
    place = lambda x, y, z: c + Vector((x, y, z))
    # A crate of slats, on two posts.
    for z in (-0.070, -0.030, 0.010):
        for y in (-0.074, 0.078):
            m.box(place(0, y, z), (0.112, 0.0065, 0.0165), chest, "wood", ink=FINE, tone=1.0 + 0.10 * (z == -0.030))
        for side, _ in SIDES:
            m.box(place(side * 0.110, 0.002, z), (0.0065, 0.078, 0.0165), chest, "wood", ink=FINE, tone=0.92)
    for side, _ in SIDES:
        for y, tall in ((-0.070, 0.150), (0.076, 0.062)):
            m.box(place(side * 0.104, y, -0.016 + tall / 2 - 0.040), (0.0105, 0.0105, tall / 2 + 0.040), chest, "wood", ink=FINE, tone=0.84)
        for z in (-0.070, 0.010):
            m.ball(place(side * 0.104, 0.090, z), (0.0050, 0.0030, 0.0050), chest, "metal", sides=8, rows=4, ink=0.0012)
        line = curve([place(side * 0.082, -0.070, 0.180), Vector((side * 0.100, 0.066, 1.482)), oval(TORSO, 1.385, side * radians(48), 0.042), oval(TORSO, 1.270, side * radians(62), 0.044), oval(TORSO, 1.165, side * radians(96), 0.044), place(side * 0.098, -0.060, -0.060)], 20)
        m.tube(line, [(0.0180, 0.0080)] * 21, [torso_weights(p) for p in line], "leather", sides=10, ink=FINE)
    m.box(place(0, 0, -0.082), (0.104, 0.074, 0.006), chest, "wood", tone=0.6, ink=FINE)
    pot = lambda z: place(0, 0.004, z)
    m.tube([pot(z) for z in (-0.074, -0.070, 0.040, 0.044, 0.046, 0.076, 0.080, 0.072)], [0.044, 0.050, 0.068, 0.070, 0.078, 0.080, 0.074, 0.066], chest, "clay", sides=22, tone=[0.8, 0.9, 1, 0.8, 1.06, 1.1, 0.8, 0.5])
    m.ball(pot(0.066), (0.068, 0.068, 0.012), chest, "leather", sides=16, rows=5, tone=0.62, ink=0)
    # It leans away from the head.
    hemp_plant(m, pot(0.070), place(0, 0.110, 0.360), 0.118, chest)


@part("extra.tote")
def tote(m):
    """A hemp-cloth shopping bag on the left hip, printed with its leaf."""
    hips = only("Hips")
    tilt = Matrix.Rotation(radians(46), 3, "Z") @ Matrix.Rotation(radians(5), 3, "X")
    c = Vector((0.194, -0.164, 0.882))
    place = lambda x, y, z: c + tilt @ Vector((x, y, z))
    rows = ((-0.112, 0.90, 0.60), (-0.104, 0.98, 0.95), (-0.050, 1.02, 1.12), (0.020, 1.0, 1.0), (0.090, 0.98, 0.80), (0.112, 0.98, 0.72), (0.108, 0.90, 0.50), (0.080, 0.86, 0.40))
    first = len(m.faces)
    m.loft([([place(0.098 * s * bend(cos(a), 4), 0.034 * d * bend(sin(a), 3), z + 0.004 * cos(2 * a)) for a in around(32)], hips) for z, s, d in rows], "lace", ends=(True, True), tone=[0.86, 0.95, 1.04, 1.06, 1.08, 1.0, 0.6, 0.4])
    bag = Cloth(m, first)
    front = lambda x, y: place(x, -0.060, y)
    hemp_print(m, bag, lambda x, y: front(x, y - 0.022), 0.068, "hemp")
    for a, b in (((-0.088, 0.090), (0.088, 0.090)), ((-0.086, -0.092), (0.086, -0.092))):
        stitches(m, bag, [front(*a), front(0, a[1]), front(*b)], "lace", 0.70, 0.013, 0.0016)
    for x, g in ((-0.078, 1), (0.078, -1)):
        crease(m, bag, [front(x, 0.060), front(x - g * 0.006, 0.0), front(x + g * 0.006, -0.060)], 0.0056, "lace", 0.80)
    # A loaf's end and a few leaves out of the top.
    for x, g in ((-0.040, -0.2), (-0.014, 0.12)):
        hemp_leaf(m, place(x, -0.004, 0.106), tilt @ Vector((0, -1, 0.25)), tilt @ Vector((g, 0, 1)), 0.064, "hemp", hips, 1.0, 5)
    m.tube([place(0.040, 0.002, z) for z in (0.070, 0.130, 0.160, 0.172)], [0.024, 0.025, 0.020, 0.008], hips, "wood", sides=12, ink=FINE, tone=1.25)
    sling(m, place(-0.086, 0, 0.104), place(0.086, 0, 0.104), -1, "lace", hips, 0.0150, 0.96, 0.7)


# --- the festival wardrobe: how it is made ----------------------------------------------------

def swing(p):
    """A long skirt goes with the hips, then the legs, and below the knee with both shins."""
    low = smooth((0.62 - p.z) / 0.20) * 0.7
    share = {k: v * (1 - low) for k, v in hang(p).items()}
    left = smooth(p.x / 0.24 + 0.5)
    for bone, part_ in (("LeftLeg", left), ("RightLeg", 1 - left)):
        if low * part_ > 0:
            share[bone] = share.get(bone, 0) + low * part_
    return dict(sorted(share.items(), key=lambda kv: -kv[1])[:4])


def gown(m, low, paint="top", folds=9, flare=0.10, slim=0.0, dye=None, hem=(), step=0.045, turns=7, wave=0.0, tone=None):
    """A skirt from the waist down to `low`. `dye(z, a)` names the paint at a place, `hem` lists bands as
    (height over the edge, half their width, paint), and `wave` ripples the dyed rows. Gives its Cloth and `place(z, a, grow)`."""
    angles = around(folds * turns)
    n, rows = len(angles), max(round((1.046 - low) / step), 3)

    def place(z, a, g=0.0):
        p = pleat(max(z, 0.66), a, g - slim * smooth((1.0 - z) / 0.30) + flare * max(0.66 - z, 0), folds)
        p.z = z
        return p

    def row(r):
        z = mix(1.046, low, r / rows)
        return [place(z + (wave * sin(a * folds * 2) * (0 < r < rows)), a) for a in angles]
    first = len(m.faces)
    m.loft([(row(r), swing) for r in range(rows + 1)], paint, tone=tone or pleat_tone(folds))
    if dye:
        for r in range(rows):
            for k in range(n):
                m.paints[first + r * n + k] = dye(mix(1.046, low, (r + 0.5) / rows), angles[k] + pi / n) or paint
    cloth = Cloth(m, first)
    for up, half, colour in hem:
        m.loft([([place(low + up + dz, a, g) for a in angles], swing) for dz, g in ((half, 0.0), (half - 0.001, 0.005), (-half, 0.005), (-half - 0.001, -0.004))], colour, tone=pleat_tone(folds, 2.0), ink=0.0022)
    # Its rows match the outside, or it would come through where the knees bend.
    under_ = [z for z in (mix(1.046, low + 0.002, r / rows) for r in range(rows + 1)) if z < 0.95]
    m.loft([([place(z, a, -0.018) for a in angles], swing) for z in under_[::1 if step > 0.03 else 2]], paint, tone=0.45, ink=0)
    bare_legs(m, min(0.90, low + (0.26 if low > 0.4 else 0.14)))
    return cloth, place


def on_skirt(place, a, z):
    """Coordinates for a print on a skirt: metres from the spot at bearing `a` and height `z`."""
    p = place(z, radians(a))
    r = max(Vector((p.x, p.y - 0.028)).length, 0.05)
    return lambda x, y: place(z + y, radians(a) + x / r, 0.006)


def on_chest(a, z, out=0.06):
    return lambda x, y: oval(TORSO, z + y, radians(a) + x / 0.150, out)


def on_sleeve(side, s, a, out=0.12):
    return lambda x, y: on_arm(side, s - y / 0.09, a + degrees(x / 0.080), out)


def decal(m, cloth, place, outline, paint, tone=1.0, lift=0.0026, mid=None):
    """One flat shape printed on cloth: `outline` runs round `mid`, in metres."""
    mid = mid or (sum(x for x, _ in outline) / len(outline), sum(y for _, y in outline) / len(outline))
    n = len(outline)
    rings = max(2, round(max(Vector((x - mid[0], y - mid[1])).length for x, y in outline) / 0.026))
    spots = [cloth.on(place(*mid), lift)]
    for f in [(i + 1) / rings for i in range(rings)]:
        spots += [cloth.on(place(mix(mid[0], x, f), mix(mid[1], y, f)), lift) for x, y in outline]
    faces = [(0, 1 + k, 1 + (k + 1) % n) for k in range(n)]
    faces += [(1 + r * n + k, 1 + (r + 1) * n + k, 1 + (r + 1) * n + (k + 1) % n, 1 + r * n + (k + 1) % n) for r in range(rings - 1) for k in range(n)]
    m.add([p for p, _, _ in spots], faces, [blend for _, _, blend in spots], paint, tone, 0)


def strip(m, cloth, place, one, two, paint, tone=1.0, lift=0.0026):
    """A printed shape between two lines of the same number of points."""
    m.loft([([cloth.on(place(*a), lift)[0], cloth.on(place(*b), lift)[0]], torso_weights) for a, b in zip(one, two)], paint, closed=False, tone=tone, ink=0)
    # It moves with what lies under it.
    for i in range(len(m.verts) - 2 * len(one), len(m.verts)):
        m.weights[i] = cloth.on(m.verts[i])[2]


def disc(s, n=14, x=0.0, y=0.0):
    return [(x + s * sin(t), y + s * cos(t)) for t in around(n)]


def petal_ring(n, s, inner=0.42, sharp=0.6, spin=0.0, each=6):
    """The outline of a flower of `n` petals."""
    return [(r * sin(t), r * cos(t)) for t in around(n * each) for r in (s * (inner + (1 - inner) * abs(cos(n * (t - spin) / 2)) ** sharp),)]


def daisy(m, on, place, s, petal="white", heart="metal", n=8, spin=0.0):
    decal(m, on, place, petal_ring(n, s, 0.40, 0.55, spin), petal, mid=(0, 0))
    decal(m, on, place, disc(s * 0.32, 10), heart, lift=0.0042, mid=(0, 0))


def sunflower(m, on, place, s, spin=0.0):
    decal(m, on, place, petal_ring(13, s, 0.58, 0.8, spin + 0.24, 4), "sun", 0.86, mid=(0, 0))
    decal(m, on, place, petal_ring(13, s * 0.88, 0.56, 0.8, spin, 4), "sun", 1.0, 0.0036, (0, 0))
    decal(m, on, place, disc(s * 0.42, 14), "leather", lift=0.0048, mid=(0, 0))
    decal(m, on, place, disc(s * 0.22, 10), "leather", 0.7, 0.0058, (0, 0))


def star(m, on, place, s, paint="metal", n=5, inner=0.42, spin=0.0, tone=1.0, lift=0.0026):
    decal(m, on, place, [(r * sin(t + spin), r * cos(t + spin)) for k, t in enumerate(around(2 * n)) for r in (s * (inner if k % 2 else 1.0),)], paint, tone, lift, (0, 0))


def sunburst(m, on, place, s, paint="metal", face="sun"):
    star(m, on, place, s, paint, 12, 0.62)
    decal(m, on, place, disc(s * 0.50, 18), face, lift=0.0040, mid=(0, 0))
    # It smiles with its eyes shut.
    for g in (-1, 1):
        crease(m, on, [place(g * s * 0.28, s * 0.06), place(g * s * 0.18, s * 0.00), place(g * s * 0.08, s * 0.06)], s * 0.035, "leather", 1.0, 0.0056, 5, 0.6)
    crease(m, on, [place(-s * 0.16, -s * 0.14), place(0, -s * 0.24), place(s * 0.16, -s * 0.14)], s * 0.035, "leather", 1.0, 0.0056, 6, 0.6)


def crescent(m, on, place, s, paint="metal", spin=0.0):
    c, d = cos(spin), sin(spin)
    way = lambda x, y: (x * c - y * d, x * d + y * c)
    outer = [way(s * -sin(t), s * cos(t)) for t in around(13, 0.0, pi)]
    inner = [way(s * -0.52 * sin(t), s * cos(t)) for t in around(13, 0.0, pi)]
    strip(m, on, place, outer, inner, paint)


def heart_shape(s):
    return [(s * 0.0625 * 16 * sin(t) ** 3, s * 0.0625 * (13 * cos(t) - 5 * cos(2 * t) - 2 * cos(3 * t) - cos(4 * t))) for t in around(26)]


def paisley(m, on, place, s, paints=("trim", "white", "accent"), flip=1, spin=0.0, lift=0.0026):
    """A curled drop, nested three deep."""
    c, d = cos(spin), sin(spin)
    for k, (size, paint) in enumerate(zip((1.0, 0.70, 0.40), paints)):
        out = []
        for t in around(26):
            x, y = 0.52 * sin(t) * abs(sin(t / 2)) ** 0.9 * size, cos(t) * size
            x += 0.42 * max((y + 0.1), 0) ** 2 * size
            y = y - 0.22 * (1 - size)
            x *= flip
            out.append((s * (x * c - y * d), s * (x * d + y * c)))
        low = (s * 0.32 * d, -s * 0.32 * c)
        decal(m, on, place, out, paint, 1.0, lift + 0.0012 * k, low)


def toadstool(m, on, place, s, cap="rose"):
    decal(m, on, place, [(-0.16 * s, 0.05 * s), (-0.20 * s, -0.75 * s), (-0.10 * s, -0.88 * s), (0.10 * s, -0.88 * s), (0.20 * s, -0.75 * s), (0.16 * s, 0.05 * s)], "white", 0.94)
    decal(m, on, place, [(s * 0.80 * bend(cos(t), 2.2), s * (0.70 * sin(t) if sin(t) > 0 else 0.16 * sin(t))) for t in around(24)], cap, lift=0.0038, mid=(0, 0.2 * s))
    for x, y, r in ((-0.38, 0.22, 0.12), (0.06, 0.40, 0.14), (0.42, 0.16, 0.11), (-0.04, 0.08, 0.09)):
        decal(m, on, place, disc(r * s, 8, x * s, y * s), "white", lift=0.0050)


def butterfly(m, on, place, s, paint="accent", spot_="white", spin=0.0):
    c, d = cos(spin), sin(spin)
    turn_ = lambda x, y: (x * c - y * d, x * d + y * c)
    for g in (-1, 1):
        decal(m, on, place, [turn_(g * s * x, s * y) for x, y in ((0.03, 0.02), (0.16, 0.46), (0.46, 0.82), (0.86, 0.86), (0.98, 0.58), (0.78, 0.20), (0.40, 0.02))], paint)
        decal(m, on, place, [turn_(g * s * x, s * y) for x, y in ((0.03, 0.00), (0.42, 0.00), (0.72, -0.16), (0.74, -0.46), (0.48, -0.70), (0.22, -0.54))], paint, 0.84)
        for x, y, r in ((0.66, 0.60, 0.13), (0.50, -0.32, 0.11)):
            decal(m, on, place, [turn_(u, v) for u, v in disc(r * s, 8, g * x * s, y * s)], spot_, lift=0.0038)
    crease(m, on, [place(*turn_(0, 0.42 * s)), place(0, 0), place(*turn_(0, -0.52 * s))], s * 0.085, "leather", 1.0, 0.0044, 5, 0.4)


def peace(m, on, place, s, paint="white", lift=0.0028):
    round_ = around(25, 0, 2 * pi - 1e-4)
    strip(m, on, place, [(s * sin(t), s * cos(t)) for t in [*around(24), 0.0]], [(s * 0.80 * sin(t), s * 0.80 * cos(t)) for t in [*around(24), 0.0]], paint, lift=lift)
    for a in (0, 180, 135, 225):
        a = radians(a)
        crease(m, on, [place(0, 0), place(s * 0.45 * sin(a), s * 0.45 * cos(a)), place(s * 0.88 * sin(a), s * 0.88 * cos(a))], s * 0.095, paint, 1.0, lift, 4, 1.0)


def granny(m, on, place, s, paints):
    """A crocheted square: ring inside ring, on a dark or pale ground."""
    for k, paint in enumerate(paints):
        r = s * (1 - k / len(paints))
        decal(m, on, place, [(r * bend(sin(t), 7), r * bend(cos(t), 7)) for t in around(16)] if k < len(paints) - 1 else petal_ring(4, r * 1.2, 0.5, 0.6), paint, 1.0, 0.0024 + 0.0011 * k, (0, 0))


def mandala(m, on, place, s, paints=("trim", "metal", "accent", "white")):
    for k, (n, r, inner, sharp) in enumerate(((16, 1.0, 0.76, 0.7), (12, 0.76, 0.66, 0.7), (8, 0.54, 0.50, 0.6), (8, 0.28, 0.6, 0.7))):
        decal(m, on, place, petal_ring(n, s * r, inner, sharp, pi / n * (k % 2), 5), paints[k], 1.0, 0.0026 + 0.0011 * k, (0, 0))
    for k in range(12):
        a = k * pi / 6
        decal(m, on, place, disc(s * 0.045, 6, s * 0.86 * sin(a), s * 0.86 * cos(a)), paints[1], lift=0.0038)


def camisole(m, paint, low=1.012, edge="trim", grow=0.0, frill=None):
    """A sleeveless bodice on two broad straps, high under the arms. Gives its Cloth."""
    skin = bodice(m, "skin", 4, -0.003, grow=-0.004, faces=1300, folds=False, flare=0.0)
    first = len(m.faces)

    def brim(a):
        d = degrees(turn(a))
        return 1.318 + 0.052 * 2.718 ** (-((d - 36) / 15) ** 2) + 0.057 * 2.718 ** (-((d - 142) / 20) ** 2) - 0.045 * 2.718 ** (-((d - 90) / 26) ** 2) + 0.015 * smooth((d - 160) / 20)
    angles = around(56)
    m.loft([*[([oval(TORSO, mix(low, brim(a), f), a, 0.015 + grow + 0.0030 * smooth((1.16 - z) / 0.1) * sin(z * 130 + 3 * turn(a))) for a in angles for z in (mix(low, brim(a), f),)], torso_weights) for f in (0, 0.05, 0.14, 0.26, 0.4, 0.55, 0.7, 0.85, 1.0)], ([oval(TORSO, brim(a), a, -0.004) for a in angles], torso_weights)], paint)
    cloth = Cloth(m, first)
    binding(m, [oval(TORSO, brim(a), a, 0.013 + grow) for a in angles], edge, 0.0065, closed=True)
    if frill:
        wavy = lambda a, f, g=0.0: oval(TORSO, brim(a) - 0.050 * f, a, 0.018 + grow + 0.014 * f + 0.006 * f * cos(22 * a) + g)
        m.loft([([wavy(a, f, g) for a in around(132)], torso_weights) for f, g in ((0, 0), (0.5, 0), (1, 0), (1, -0.006), (0.3, -0.006))], frill, tone=[0.82, 0.95, 1.04, 0.7, 0.6], ink=FINE)
    for side, _ in SIDES:
        line = curve([oval(TORSO, 1.355, side * radians(36), 0.013), oval(TORSO, 1.405, side * radians(40), 0.012), Vector((side * 0.088, 0.046, 1.460)),
                      oval(TORSO, 1.405, pi - side * radians(40), 0.012), oval(TORSO, 1.360, pi - side * radians(38), 0.013)], 14)
        line = [skin.on(p + (p - Vector((p.x * 0.4, 0.046, 1.36))).normalized() * 0.04, 0.008 if 0 < i < 14 else 0.016)[0] for i, p in enumerate(line)]
        m.tube(line, [(0.024, 0.006)] * 15, [torso_weights(p) for p in line], paint, sides=8, ink=FINE)
    return cloth


def arm_at(side, s):
    """The arm at joint `s`, which may fall between two: the place, its radius and weights."""
    _, path, radii, weights = limb(side)
    k = min(int(s), len(path) - 2)
    f = s - k
    blend = {b: mix(weights[k].get(b, 0), weights[k + 1].get(b, 0), f) for b in {*weights[k], *weights[k + 1]}}
    return path[k].lerp(path[k + 1], f), mix(radii[k], radii[k + 1], f), blend


def bell_sleeves(m, paint, start=3.6, big=0.050, edge="trim", lining=None, last=8, fringe_=None, base=0.031):
    """Sleeves that open out from joint `start` of the arm to the wrist, set over the end of a short one."""
    for side, _ in SIDES:
        n = 7
        spots = [arm_at(side, mix(start, last, i / n)) for i in range(n + 1)]
        # Set outward as they widen, so they hang clear of the body.
        spine = [p + Vector((side * big * 0.45 * (i / n), 0, 0)) for i, (p, _, _) in enumerate(spots)]
        size = [r + base + (big - 0.018) * (i / n) ** 1.6 for i, (_, r, _) in enumerate(spots)]
        weights = [w for _, _, w in spots]
        m.tube(spine, size, weights, paint, sides=24, ends=(True, False), tone=lambda p: 0.95 + 0.05 * sin(p.y * 160))
        m.tube(spine[1:], [r - 0.009 for r in size[1:]], weights[1:], lining or paint, sides=24, ends=(False, False), tone=0.5, ink=0)
        way = facing(spine[-1] - spine[-2])
        ring(m, spine[-1], size[-1] - 0.003, size[-1] - 0.003, 0.0070, weights[-1], edge, way, n=28, tall=0.012)
        if fringe_:
            for t in around(26):
                p = spine[-1] + way @ Vector((size[-1] * cos(t), size[-1] * sin(t), 0))
                m.tube([p, p - Vector((0, 0, 0.024)), p - Vector((0, 0, 0.050))], [0.0058, 0.0062, 0.0020], weights[-1], fringe_, sides=5, ink=0.0020)


def full_sleeves(m, paint, start=1.6, puff=0.030, cuffs="trim", last=8, base=0.027):
    """Gathered sleeves, slack above a tight cuff."""
    n = 12
    for side, _ in SIDES:
        spots = [arm_at(side, mix(start, last, i / n)) for i in range(n + 1)]
        rings = []
        for i, (p, r, blend) in enumerate(spots):
            f = i / n
            way = facing(spots[min(i + 1, n)][0] - spots[max(i - 1, 0)][0])
            r += mix(base, 0.010, smooth((f - 0.72) / 0.28)) + puff * sin(pi * f ** 1.6) ** 0.9
            # Gathers run in from the cuff.
            tight = 0.0042 * smooth(1 - (n - i) / 4)
            rings.append(([p + way @ Vector(((r + tight * cos(t * 12)) * cos(t), (r + tight * cos(t * 12)) * sin(t), 0)) for t in around(48)], blend))
        m.loft(rings, paint, ends=(True, True), tone=[mix(0.84, 1.0, smooth((n - i) / 2)) for i in range(n + 1)])
        p, r, blend = spots[-1]
        ring(m, p, r + 0.012, r + 0.012, 0.0085, blend, cuffs, facing(p - spots[-3][0]), n=24, tall=0.016)


def mantle(a, f, g=0.0):
    """Cloth lying round the neck and over the shoulders: `f` runs from the neck (0) down to the elbows (1)."""
    flat = smooth(min(f / 0.62, 1))
    rx, ry = 0.074 + 0.196 * flat + 0.030 * f + g, 0.070 + 0.112 * flat + 0.030 * f + g
    fall_ = max(f - 0.42, 0) / 0.58
    z = 1.462 - 0.075 * min(f / 0.42, 1) ** 1.5 - fall_ * (0.255 + 0.090 * abs(cos(a)) ** 1.6)
    return Vector((bend(sin(a), 2.2) * rx, 0.046 - bend(cos(a), 2.2) * ry, z))


def mantle_weights(p):
    share = 0.60 * smooth((abs(p.x) - 0.145) / 0.11)
    arm = ("Left" if p.x > 0 else "Right") + "Arm"
    blend = {bone: w * (1 - share) for bone, w in torso_weights(p).items()}
    blend[arm] = blend.get(arm, 0) + share
    return blend


def flounce(m, paint, start=0.16, stop=0.52, waves=22, edge=None, deep=0.011):
    """A gathered frill round the shoulders."""
    n = waves * 6
    place = lambda a, t, g=0.0: mantle(a, mix(start, stop, t), 0.006 + g + deep * t * cos(waves * a)) - Vector((0, 0, 0.004 * t * cos(waves * a)))
    first = len(m.faces)
    m.loft([([place(a, t, g) for a in around(n)], mantle_weights) for t, g in ((0, 0), (0.25, 0), (0.5, 0), (0.75, 0), (1, 0), (1, -0.006), (0.5, -0.006))], paint, tone=[0.80, 0.90, 0.96, 1.0, 1.03, 0.7, 0.55])
    if edge:
        binding(m, [place(a, 1.0, 0.001) for a in around(n)], edge, 0.0042, weights=mantle_weights, closed=True)
    ring(m, (0, 0.046, 1.448), 0.086, 0.081, 0.0085, only("Spine2"), edge or paint, n=28)
    return place


def fringe(m, line, long, weights, paint, thick=0.0060, tone=1.0):
    """Tassels hung along a line of points."""
    for k, p in enumerate(line):
        lean = 0.003 * (-1) ** k
        m.tube([p + Vector((0, 0, 0.004)), p - Vector((lean, 0, long * 0.55)), p - Vector((-lean, 0, long))], [thick, thick * 1.05, thick * 0.35], weights(p) if callable(weights) else weights, paint, sides=5, ink=0.0020, tone=tone * (0.93 + 0.07 * (k % 2)))


def sash(m, paint, low=1.012, high=1.062, grow=0.022, tails=True, side=1):
    """A wide soft belt over the waist of a dress, knotted at the hip."""
    m.loft([([oval(TORSO, z, a, grow + g) for a in around(40)], torso_weights) for z, g in ((low - 0.002, -0.006), (low, 0.006), ((low + high) / 2, 0.009), (high, 0.004), (high + 0.002, -0.010))], paint, ink=FINE, tone=[0.8, 0.94, 1.02, 0.96, 0.8])
    if tails:
        knot = oval(TORSO, (low + high) / 2, side * radians(38), grow + 0.018)
        m.ball(knot, (0.021, 0.018, 0.022), torso_weights(knot), paint, ink=FINE)
        for x, long in ((-0.018, 0.17), (0.022, 0.21)):
            end = [knot, knot + Vector((x * 0.6, -0.022, -0.05)), knot + Vector((x, -0.040, -long * 0.6)), knot + Vector((x * 1.3, -0.052, -long))]
            m.tube(curve(end, 7), [(w, 0.005) for w in (0.010, 0.014, 0.018, 0.021, 0.022, 0.023, 0.024, 0.020)], [hang(p) for p in curve(end, 7)], paint, sides=8, ink=FINE, tone=0.95)


def ties(m, z=1.380):
    """A slit at the throat laced with a tasselled cord."""
    knot = oval(TORSO, z, 0, 0.026)
    chest = only("Spine2")
    tie_bow(m, knot, Vector((1, 0, 0)), Vector((0, 0, -1)), chest, "trim", 0.0042, 1.1)
    for g in (-1, 1):
        p = knot + Vector((g * 0.024, -0.006, -0.040))
        m.tube([p, p - Vector((0, 0, 0.022))], [0.0055, 0.0085], chest, "trim", sides=8, ink=0.0018)


RAINBOW = ("rose", "sun", "hemp", "sky", "plum")


# --- hippie dresses ---------------------------------------------------------------------------

@part("top.sunmaxi")
def sunmaxi(m):
    """A long strappy dress with sunflowers climbing from the hem."""
    cloth = camisole(m, "top", frill="top")
    skirt_, place = gown(m, 0.170, "top", 8, 0.06, 0.035, hem=((0.014, 0.014, "trim"), (0.050, 0.005, "trim")))
    for k, a in enumerate(range(0, 360, 45)):
        z = 0.330 + 0.060 * (k % 2)
        crease(m, skirt_, [on_skirt(place, a, z)(0, -0.10), on_skirt(place, a, z)(0.012, -0.05), on_skirt(place, a, z)(0, 0)], 0.0060, "hemp", 0.9, 0.0022, 6, 0.8)
        for g in (-1, 1):
            decal(m, skirt_, on_skirt(place, a, z - 0.070), [(0, 0), (g * 0.018, 0.016), (g * 0.040, 0.018), (g * 0.026, 0.002)], "hemp")
        sunflower(m, skirt_, on_skirt(place, a, z), 0.050, k)
    for a, z in ((22, 0.62), (-34, 0.70), (100, 0.66), (170, 0.60), (-110, 0.62)):
        sunflower(m, skirt_, on_skirt(place, a, z), 0.030, a)
    sash(m, "trim")


@part("top.tiedye")
def tiedye(m):
    """A swinging tee dress, dyed in rippled rings of every colour."""
    first = len(m.faces)
    bodice(m, "top", 4, 0.024, grow=0.014, low=1.010, flare=0.012, faces=2100)
    step = 0.042
    for side, _ in SIDES:
        for k in range(12):
            m.cut(first, (0, 0, 1.000 + step * k), (side * -0.42, 0, 1), lambda p: p.x * side > 0)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        m.paints[n] = RAINBOW[int((c.z - abs(c.x) * 0.42 - 0.60) / step) % 5]
    cloth = Cloth(m, first)
    dye = lambda z, a: RAINBOW[int((z - 0.60) / step + 0.001) % 5]
    skirt_, place = gown(m, 0.640, "top", 9, step=0.0203, dye=dye, wave=0.012, turns=8, hem=((0.006, 0.006, "plum"),))
    # Pale bursts where the string was.
    for on, spot_, s in ((cloth, on_chest(0, 1.235), 0.050), (skirt_, on_skirt(place, 40, 0.80), 0.048), (skirt_, on_skirt(place, -60, 0.76), 0.056), (skirt_, on_skirt(place, 160, 0.80), 0.052)):
        decal(m, on, spot_, petal_ring(11, s, 0.55, 1.4, 0, 4), "white", mid=(0, 0))
        decal(m, on, spot_, petal_ring(9, s * 0.52, 0.55, 1.2, 0.2, 4), "sun", lift=0.0038, mid=(0, 0))
    neckline(m, "plum")
    sash(m, "plum", tails=False)


@part("top.prairie")
def prairie(m):
    """A calico prairie dress: a high frilled neck, full sleeves and a deep flounce at the hem."""
    cloth = bodice(m, "top", 3, 0.014, grow=0.010, low=1.010, faces=1900)
    full_sleeves(m, "top", 1.6, 0.036, "white")
    skirt_, place = gown(m, 0.240, "top", 9, 0.06, 0.020, hem=((0.012, 0.010, "trim"), (0.085, 0.006, "white")))
    ruffle(m, "white", 0.195, -0.004, 9, 0.050, 3, swing, place)
    # A white yoke edged with lace.
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.300, 1.420, (v + 1) / 2), radians(u * mix(26, 40, (v + 1) / 2)), 0.05), "white", 1.0, 0.0042, 8, 6, 0.002)
    for z in (1.330, 1.365, 1.398):
        crease(m, cloth, [oval(TORSO, z, radians(a), 0.06) for a in (-28, 0, 28)], 0.0022, "trim", 1.0, 0.0064, 8, 1.0)
    first = len(m.faces)
    m.loft([([oval(TORSO, 1.425 + dz, a, g + 0.004 * w * cos(14 * a)) for a in around(84)], only("Spine2")) for dz, g, w in ((-0.004, 0.012, 0), (0.016, 0.016, 0.3), (0.030, 0.026, 1), (0.030, 0.020, 1), (0.008, 0.006, 0))], "white", tone=[0.85, 0.96, 1.04, 0.7, 0.6], ink=FINE)
    button(m, cloth, oval(TORSO, 1.412, 0, 0.06), "metal", 0.0090, 0.010)
    for a, z in [(a + 20 * (r % 2), 0.40 + 0.115 * r) for r in range(5) for a in range(0, 360, 60 if r < 4 else 72)]:
        daisy(m, skirt_, on_skirt(place, a, z), 0.020, "white", "metal", 5)
    for a, z in ((-52, 1.25), (52, 1.25), (30, 1.16), (-28, 1.17), (0, 1.12), (150, 1.30), (-150, 1.22), (180, 1.15)):
        daisy(m, cloth, on_chest(a, z), 0.018, "white", "metal", 5)
    sash(m, "trim", 1.016, 1.052, tails=False)
    big_bow(m, oval(TORSO, 1.036, pi, 0.046), 0.62, "trim", torso_weights(Vector((0, 0.1, 1.036))), Matrix.Rotation(pi, 3, "Z"))


@part("top.peasant")
def peasant(m):
    """A gauzy dress with bell sleeves, stitched with flowers at the breast and hem."""
    cloth = bodice(m, "top", 5, 0.018, grow=0.014, low=1.010, faces=2000, puff=0.008)
    bell_sleeves(m, "top", 3.6, 0.052, "trim")
    skirt_, place = gown(m, 0.440, "top", 10, 0.09, 0.010, hem=((0.012, 0.012, "trim"), (0.110, 0.005, "accent")))
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.200, 1.410, (v + 1) / 2), radians(u * mix(15, 25, (v + 1) / 2)), 0.05), "white", 1.0, 0.0040, 6, 9, 0.002)
    for g in (-1, 1):
        crease(m, cloth, [oval(TORSO, z, radians(g * a), 0.06) for z, a in ((1.208, 13), (1.30, 17), (1.400, 22))], 0.0060, "trim", 1.0, 0.0066, 12, 1.0)
        daisy(m, cloth, on_chest(g * 9, 1.262), 0.021, "rose", "sun", 6)
        for y, s in ((1.315, 0.016), (1.225, 0.014)):
            daisy(m, cloth, on_chest(g * 10, y), s, "accent", "sun", 5)
        for y in (1.243, 1.290):
            decal(m, cloth, on_chest(g * 5, y), [(0, 0.009), (0.006, 0), (0, -0.009), (-0.006, 0)], "hemp", lift=0.0062)
    crease(m, cloth, [oval(TORSO, z, 0, 0.06) for z in (1.405, 1.370, 1.335)], 0.0026, "top", 0.55, 0.0064, 6, 1.0)
    for k, a in enumerate(range(0, 360, 30)):
        daisy(m, skirt_, on_skirt(place, a, 0.505), 0.026 if k % 2 else 0.034, ("rose", "accent")[k % 2], "sun", 6)
        decal(m, skirt_, on_skirt(place, a + 15, 0.505), [(0, 0.018), (0.009, 0), (0, -0.018), (-0.009, 0)], "hemp")
    neckline(m, "trim", 0.009)
    ties(m)
    sash(m, "accent", 1.020, 1.048, tails=True)


@part("top.modmini")
def modmini(m):
    """A flower-power swing dress: huge daisies, a white collar and flared cuffs."""
    cloth = bodice(m, "top", 5, 0.014, grow=0.012, low=1.000, faces=2000, folds=False)
    bell_sleeves(m, "top", 3.6, 0.046, "white")
    skirt_, place = gown(m, 0.650, "top", 6, slim=0.02, turns=10, hem=((0.012, 0.012, "white"),))
    for a, z, s in ((0, 0.80, 0.082), (72, 0.76, 0.070), (142, 0.84, 0.074), (212, 0.77, 0.078), (288, 0.84, 0.072), (36, 0.935, 0.040), (-34, 0.700, 0.036), (180, 0.925, 0.042)):
        daisy(m, skirt_, on_skirt(place, a, z), s, "white", "sun", 8, a)
    for a, z, s in ((-22, 1.17, 0.050), (34, 1.25, 0.040), (165, 1.24, 0.058)):
        daisy(m, cloth, on_chest(a, z), s, "white", "sun", 8, a)
    collar(m, "white", 1.0, 0.2, 0.004, 0)


@part("top.patchwork")
def patchwork(m):
    """A pinafore pieced from every scrap in the basket, over a plain blouse."""
    cloth = bodice(m, "white", 6, 0.018, grow=0.006, low=1.012, faces=2100)
    rumple(m, cloth, "white", 6)
    for side, _ in SIDES:
        cuff(m, side, 6, 0.018, 0.012, "white", 0.010, 0.95)
    collar(m, "white", 0.98, 0.3)
    scraps = ("top", "accent", "trim", "rose", "sky", "sun", "band", "plum")
    cell = lambda z, a: scraps[(int((a % (2 * pi)) / (pi / 6)) * 3 + int((1.046 - z) / 0.1015) * 5) % 8]
    skirt_, place = gown(m, 0.540, "top", 6, slim=0.010, turns=10, step=0.051, dye=cell, hem=((0.010, 0.010, "trim"),))
    # The thread that holds it together.
    for r in range(1, 5):
        for a in range(0, 360, 60):
            stitches(m, skirt_, [place(1.046 - 0.1012 * r + 0.004, radians(a + b), 0.006) for b in (0, 20, 40, 60)], "white", 1.0, 0.026, 0.0020)
    for k in range(0, 12, 2):
        for g in (0, 1):
            stitches(m, skirt_, [place(z, (k + g) * pi / 6 + 0.02, 0.006) for z in (0.98, 0.80, 0.57)], "white", 1.0, 0.030, 0.0020)
    daisy(m, skirt_, on_skirt(place, 15, 0.795), 0.034)
    decal(m, skirt_, on_skirt(place, -45, 0.69), heart_shape(0.034), "white")
    sunflower(m, skirt_, on_skirt(place, 75, 0.69), 0.036)
    star(m, skirt_, on_skirt(place, 165, 0.79), 0.036, "white")
    # The bib and its straps.
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.030, 1.295, (v + 1) / 2), radians(u * mix(42, 34, (v + 1) / 2)), 0.05), "top", 1.0, 0.0070, 8, 8)
    patch(m, cloth, lambda u, v: oval(TORSO, 1.190 + 0.045 * v, radians(-13 + 13 * u), 0.05), "rose", 1.0, 0.0105, 4, 4, 0.002)
    patch(m, cloth, lambda u, v: oval(TORSO, 1.190 + 0.045 * v, radians(13 + 13 * u), 0.05), "sun", 1.0, 0.0105, 4, 4, 0.002)
    daisy(m, Cloth(m, len(m.faces) - 60), on_chest(13, 1.190), 0.026)
    for side, _ in SIDES:
        shoulder_strap(m, [oval(TORSO, 1.280, side * radians(28), 0.026), oval(TORSO, 1.360, side * radians(34), 0.026), Vector((side * 0.088, 0.020, 1.462)), Vector((side * 0.088, 0.100, 1.458)), oval(TORSO, 1.330, pi - side * radians(24), 0.024), oval(TORSO, 1.060, pi - side * radians(20), 0.026)], "top", 0.0165, 20, 1.0, None)
        m.ball(oval(TORSO, 1.276, side * radians(28), 0.036), (0.011, 0.006, 0.011), torso_weights, "metal", sides=10, rows=5, ink=0.0018)
    waistband(m, "trim", 1.036, 0.018, 0.012, 1.0, False)


@part("top.crochet")
def crochet(m):
    """Granny squares, crocheted and joined, with a scalloped edge."""
    cloth = bodice(m, "top", 4, 0.020, grow=0.012, low=1.010, faces=2000, flare=0.008, folds=False)
    skirt_, place = gown(m, 0.660, "top", 6, slim=0.03, turns=10, hem=((0.004, 0.006, "white"),), tone=lambda p: 1.0)
    sets = (("white", "rose", "sun", "white"), ("white", "sky", "white", "rose"), ("white", "accent", "sun", "plum"), ("white", "sun", "rose", "sky"))
    for r, z in enumerate((0.945, 0.845, 0.745)):
        number = (9, 11, 13)[r]
        for k in range(number):
            granny(m, skirt_, on_skirt(place, k * 360 / number, z), 0.044, sets[(k + r) % 4])
    for r, z in enumerate((1.120, 1.215, 1.310)):
        for k, a in enumerate(range(0, 360, 40)):
            if r == 2 and 50 < turn(radians(a)) * 57.3 < 130:
                continue
            granny(m, cloth, on_chest(a, z), 0.041, sets[(k + r + 1) % 4])
    for k in range(40):
        a = k * pi / 20
        m.ball(place(0.652, a, 0.002), (0.020, 0.008, 0.018), swing(place(0.652, a)), "white", Matrix.Rotation(a, 3, "Z"), sides=8, rows=4, ink=0.0022)
    for side, _ in SIDES:
        cuff(m, side, 4, 0.026, 0.008, "white", 0.008)
    neckline(m, "white")
    sash(m, "accent", 1.024, 1.044, tails=False)


@part("top.mandala")
def mandala_dress(m):
    """A long sleeveless dress with one great mandala across the skirt and a small one at the breast."""
    cloth = camisole(m, "top", edge="metal")
    skirt_, place = gown(m, 0.170, "top", 8, 0.05, 0.045, hem=((0.016, 0.016, "accent"), (0.052, 0.004, "metal"), (0.074, 0.004, "white")))
    mandala(m, skirt_, on_skirt(place, 0, 0.620), 0.150)
    for a in (120, -120):
        mandala(m, skirt_, on_skirt(place, a, 0.560), 0.110)
    mandala(m, cloth, on_chest(0, 1.200), 0.072)
    for k in range(14):
        a = k * 360 / 14
        decal(m, skirt_, on_skirt(place, a, 0.292), [(0, 0.034), (0.017, 0), (0, -0.020), (-0.017, 0)], ("trim", "metal")[k % 2])
    sash(m, "accent", 1.018, 1.050, tails=True, side=-1)


@part("top.kaftan")
def kaftan(m):
    """A flowing kaftan to the ankle, wide in the arm, with a jewelled neck."""
    cloth = bodice(m, "top", 4, 0.026, grow=0.024, low=1.000, faces=2000)
    bell_sleeves(m, "top", 2.5, 0.074, "metal", "accent", base=0.038)
    skirt_, place = gown(m, 0.150, "top", 7, 0.03, 0.030, turns=9, hem=((0.022, 0.022, "trim"), (0.022, 0.006, "metal"), (0.070, 0.005, "metal")))
    m.loft([([oval(TORSO, z, a, g) for a in around(40)], torso_weights) for z, g in ((0.995, 0.040), (1.040, 0.038), (1.085, 0.026))], "top", ink=0, tone=0.97)
    # A long panel down the front, a keyhole neck, and stones.
    whole = Cloth(m, 0)
    front = lambda z, a: oval(TORSO, z, a, 0.06) if z > 1.02 else place(z, a * 0.75, 0.05 if z > 0.93 else 0.006)
    for g in (-1, 1):
        banding(m, whole, [front(z, g * radians(9)) for z in (1.330, 1.200, 1.090, 0.98, 0.80, 0.60, 0.40, 0.180)], 0.0110, "trim", 1.0, 0.0050, 26)
        crease(m, whole, [front(z, g * radians(9)) for z in (1.330, 1.200, 1.090, 0.98, 0.80, 0.60, 0.40, 0.180)], 0.0030, "metal", 1.0, 0.0085, 26, 1.0)
    first = len(m.faces)
    rows = [([mantle(a, f, 0.012) for a in around(56)], mantle_weights) for f in (0.02, 0.10, 0.20, 0.30)]
    m.loft(rows, "trim", ink=FINE)
    yoke = Cloth(m, first)
    binding(m, [mantle(a, 0.30, 0.014) for a in around(56)], "metal", 0.0052, weights=mantle_weights, closed=True)
    binding(m, [mantle(a, 0.03, 0.012) for a in around(56)], "metal", 0.0060, weights=mantle_weights, closed=True)
    for k in range(18):
        p, out, blend = yoke.on(mantle(k * pi / 9, 0.18, 0.05), 0.002)
        m.ball(p, (0.0090, 0.0090, 0.0045), blend, ("sky", "rose", "sun")[k % 3], facing(out), sides=9, rows=4, ink=0.0016)
    for z in (1.300, 1.250, 1.200):
        m.ball(oval(TORSO, z, 0, 0.034), (0.012, 0.006, 0.014), torso_weights, "sky", sides=10, rows=5, ink=0.0018)


@part("top.wrapdress")
def wrapdress(m):
    """A crossed dress in paisley, tied at the hip, with fluttering sleeves."""
    cloth = bodice(m, "top", 3, 0.016, grow=0.012, low=1.010, faces=1900)
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        way = facing(path[3] - path[1])
        flutter = lambda t, f, g=0.0: path[1].lerp(path[3], 0.45 + 0.75 * f) + way @ Vector(((0.066 + 0.030 * f + 0.008 * f * cos(9 * t) + g) * cos(t), (0.066 + 0.030 * f + 0.008 * f * cos(9 * t) + g) * sin(t), 0))
        m.loft([([flutter(t, f, g) for t in around(54)], weights[2]) for f, g in ((0, 0), (0.35, 0), (0.7, 0), (1, 0), (1, -0.006), (0.3, -0.007))], "top", tone=[0.85, 0.95, 1, 1.04, 0.7, 0.5])
        binding(m, [flutter(t, 1.0) for t in around(54)], "trim", 0.0040, weights=lambda p: weights[2], closed=True)
    skirt_, place = gown(m, 0.420, "top", 7, 0.08, 0.012, turns=9, hem=((0.010, 0.010, "trim"),))
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.325, 1.444, (v + 1) / 2), radians(u * mix(2, 40, (v + 1) / 2)), 0.05), "skin", 0.96, 0.0034, 8, 7, 0)
    for side, lift in ((-1, 0.0060), (1, 0.0095)):
        line = [Vector((0, 0.160, 1.440)), Vector((side * 0.085, 0.120, 1.445)), Vector((side * 0.105, 0.040, 1.440)), oval(TORSO, 1.395, side * radians(32), 0.05), oval(TORSO, 1.318, side * radians(4), 0.05), oval(TORSO, 1.200, side * radians(-26), 0.05), oval(TORSO, 1.060, side * radians(-48), 0.05)]
        banding(m, cloth, line, 0.0130, "trim", 1.0, lift, 22)
    # The edge of the wrap falls away to the side.
    banding(m, skirt_, [place(z, radians(a), 0.006) for z, a in ((1.03, 40), (0.86, 36), (0.66, 27), (0.440, 12))], 0.0110, "trim", 1.0, 0.0050, 16)
    for k, (a, z) in enumerate(((-20, 0.80), (-58, 0.62), (-95, 0.82), (62, 0.80), (96, 0.60), (140, 0.80), (178, 0.60), (218, 0.80), (-22, 0.56), (50, 0.56))):
        paisley(m, skirt_, on_skirt(place, a, z), 0.056, ("accent", "white", "trim"), (-1) ** k, 0.4 * (-1) ** k)
    for a, z, g in ((-38, 1.20, 1), (42, 1.13, -1), (160, 1.25, 1), (-150, 1.17, -1)):
        paisley(m, cloth, on_chest(a, z), 0.036, ("accent", "white", "trim"), g, 0.3 * g)
    sash(m, "trim", 1.012, 1.056)


@part("top.hempdress")
def hempdress(m):
    """A hemp-cloth pinafore dress printed with its own leaf, with deep pockets."""
    cloth = camisole(m, "top", edge="accent")
    skirt_, place = gown(m, 0.600, "top", 7, slim=0.012, turns=9, hem=((0.014, 0.014, "accent"),))
    for r, z in enumerate((0.930, 0.800, 0.680)):
        number = (5, 7, 9)[r]
        for k in range(number):
            a = (k + 0.5 * r) * 360 / number
            if r == 1 and 24 < turn(radians(a)) * 57.3 < 72:
                continue
            hemp_print(m, skirt_, on_skirt(place, a, z), 0.050, "hemp", vein=0, spin=(-16, 14)[k % 2])
    for side, _ in SIDES:
        patch(m, skirt_, lambda u, v: place(0.850 + 0.060 * v - 0.010 * (1 - u * u) * (v < -0.9), side * radians(46 + 17 * u), 0.006), "accent", 1.0, 0.0080, 6, 5)
        bag = Cloth(m, len(m.faces) - 40)
        hemp_leaf(m, place(0.905, side * radians(48), 0.012), place(0.905, side * radians(48), 0.012) - Vector((0, 0.028, 0.905)), Vector((side * 0.2, 0, 1)), 0.050, "hemp", hang(Vector((side * 0.1, 0, 0.9))), 1.0, 5)
    hemp_print(m, cloth, on_chest(0, 1.180), 0.082, "accent")
    for z in (1.29,):
        for g in (-1, 1):
            button(m, cloth, oval(TORSO, z + 0.03, radians(g * 34), 0.05), "wood", 0.0110, 0.004)
    sash(m, "accent", 1.022, 1.046, tails=False)


@part("top.lace")
def lace_dress(m):
    """Tier on tier of cream lace, off the shoulder over a slip."""
    cloth = camisole(m, "top", edge="top")
    flounce(m, "top", 0.26, 0.60, 20, "trim")
    skirt_, place = gown(m, 0.300, "top", 9, 0.07, 0.030, hem=((0.006, 0.006, "trim"),))
    for top, z in ((1.020, 0.780), (0.810, 0.545), (0.575, 0.300)):
        fold = lambda a, f, g=0.0: place(mix(top, z, f), a, 0.006 + 0.016 * f + 0.0045 * smooth(f * 6) * (1 - 0.5 * f) * cos(a * 27) + g)
        m.loft([([fold(a, f, g) for a in around(162)], swing) for f, g in ((0, 0), (0.06, 0), (0.2, 0), (0.45, 0), (0.72, 0), (1, 0), (1, -0.006), (0.72, -0.007))], "top", tone=[0.76, 0.88, 0.95, 0.98, 1.0, 1.02, 0.6, 0.5])
        # Scallops, each with its eyelet.
        for k in range(36):
            a = k * pi / 18
            p = place(z + 0.002, a, 0.021)
            m.ball(p, (0.026, 0.006, 0.020), swing(p), "top", Matrix.Rotation(a, 3, "Z"), sides=8, rows=4, ink=0.0022, tone=1.02)
            m.ball(place(z + 0.002, a, 0.028), (0.0070, 0.0020, 0.0070), swing(p), "trim", Matrix.Rotation(a, 3, "Z"), sides=6, rows=3, ink=0)
    sash(m, "trim", 1.018, 1.050)


@part("top.moondress")
def moondress(m):
    """Midnight velvet with the moon, the sun and a sky of gold stars."""
    cloth = bodice(m, "top", 5, 0.014, grow=0.010, low=1.010, faces=2000)
    bell_sleeves(m, "top", 3.6, 0.060, "metal", "plum")
    skirt_, place = gown(m, 0.170, "top", 8, 0.07, 0.030, hem=((0.012, 0.012, "metal"),))
    crescent(m, skirt_, on_skirt(place, 8, 0.720), 0.075, "metal")
    sunburst(m, skirt_, on_skirt(place, 130, 0.700), 0.085)
    sunburst(m, skirt_, on_skirt(place, -105, 0.640), 0.075)
    rnd = random.Random(8)
    for k in range(30):
        a, z = k * 137.5 % 360, 0.24 + 0.024 * k
        if (abs((a - 8 + 180) % 360 - 180) < 26 and abs(z - 0.72) < 0.10) or (abs(a - 130) < 28 and abs(z - 0.70) < 0.11) or (abs(a - 255) < 28 and abs(z - 0.64) < 0.10):
            continue
        star(m, skirt_, on_skirt(place, a, z), (0.024, 0.014, 0.018)[k % 3], ("metal", "white", "metal")[k % 3], (5, 4, 4)[k % 3], (0.42, 0.30, 0.30)[k % 3], rnd.uniform(-0.4, 0.4))
    crescent(m, cloth, on_chest(0, 1.250), 0.036, "metal")
    for a, z, s in ((18, 1.285, 0.013), (-20, 1.225, 0.011), (30, 1.19, 0.015), (-42, 1.30, 0.012), (-34, 1.13, 0.014), (160, 1.28, 0.016), (-155, 1.18, 0.014), (180, 1.12, 0.012)):
        star(m, cloth, on_chest(a, z), s, "metal", 4, 0.30)
    neckline(m, "metal", 0.008)
    sash(m, "metal", 1.026, 1.040, 0.018, False)


@part("top.pinafore")
def pinafore(m):
    """A denim pinafore with toadstools stitched on, over a striped tee."""
    first = len(m.faces)
    cloth = bodice(m, "white", 5, 0.018, grow=0.006, low=1.012, faces=2000)
    for k in range(18):
        m.cut(first, (0, 0, 1.012 + 0.0245 * k), (0, 0, 1), lambda p: True)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        if int((c.z - 0.963) / 0.0245) % 2:
            m.paints[n] = "band"
    cloth = Cloth(m, first)
    neckline(m, "white")
    for side, _ in SIDES:
        cuff(m, side, 5, 0.018, 0.010, "white", 0.009)
    skirt_, place = gown(m, 0.620, "bottom", 6, slim=0.016, turns=10, hem=((0.012, 0.012, "bottom"),))
    first = len(m.faces)
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.030, 1.310, (v + 1) / 2), radians(u * mix(46, 32, (v + 1) / 2)), 0.05), "bottom", 1.0, 0.0080, 8, 9)
    bib = Cloth(m, first)
    for g in (-1, 1):
        stitches(m, bib, [oval(TORSO, z, radians(g * a), 0.06) for z, a in ((1.05, 41), (1.17, 35), (1.295, 29))], "metal", 1.0, 0.014, 0.0016)
    toadstool(m, bib, on_chest(-9, 1.190), 0.046)
    toadstool(m, bib, on_chest(12, 1.165), 0.032, "sun")
    for k, a in enumerate(range(0, 360, 40)):
        (toadstool if k % 2 == 0 else daisy)(m, skirt_, on_skirt(place, a, 0.700 + 0.014 * (k % 2)), 0.042 if k % 2 == 0 else 0.026)
        crease(m, skirt_, [on_skirt(place, a + 20, 0.660)(x, y) for x, y in ((-0.012, -0.012), (-0.004, 0.012), (-0.010, 0.034))], 0.0050, "hemp", 1.0, 0.0024, 5, 0.3)
    for side, _ in SIDES:
        shoulder_strap(m, [oval(TORSO, 1.290, side * radians(26), 0.027), oval(TORSO, 1.365, side * radians(33), 0.027), Vector((side * 0.088, 0.020, 1.464)), Vector((side * 0.088, 0.100, 1.460)), oval(TORSO, 1.330, pi - side * radians(24), 0.024), oval(TORSO, 1.060, pi + side * radians(12), 0.026)], "bottom", 0.0165, 20, 1.0, None)
        m.ball(oval(TORSO, 1.284, side * radians(26), 0.038), (0.012, 0.006, 0.012), torso_weights, "metal", sides=10, rows=5, ink=0.0018)
        patch(m, skirt_, lambda u, v: place(0.900 + 0.046 * v, side * radians(52 + 17 * u), 0.006), "bottom", 1.06, 0.0060, 5, 3, 0.0022)
    waistband(m, "bottom", 1.036, 0.020, 0.012, 0.92)


# --- hippie tops and bottoms ------------------------------------------------------------------

@part("top.fringevest")
def fringevest(m):
    """A suede waistcoat, long fringe swinging from its hem, over a full-sleeved blouse."""
    cloth = bodice(m, "top", 3, 0.012, grow=0.006, low=1.012, faces=1700)
    full_sleeves(m, "top", 1.6, 0.034, "top")
    neckline(m, "top", 0.010)
    vest(m)
    line = [oval(TORSO, 1.044 + 0.006 * cos(3 * a), a, 0.036 + over_belt(1.05)) for a in around(46, radians(9), radians(351))]
    fringe(m, line, 0.125, lambda p: mix_weights(p), "accent", 0.0066)
    for a in (28, -28):
        for k, z in enumerate((1.300, 1.270, 1.240)):
            p = oval(TORSO, z, radians(a), 0.046)
            m.ball(p, 0.0066, torso_weights(p), ("sky", "white", "rose")[k], sides=8, rows=5, ink=0.0016)


def mix_weights(p):
    """For what hangs from a top over the hips."""
    return torso_weights(Vector((p.x, p.y, 1.02)))


@part("top.bellblouse")
def bellblouse(m):
    """A cropped-sleeve festival blouse: a frill round the shoulders and great bell cuffs."""
    cloth = bodice(m, "top", 5, 0.014, grow=0.010, low=1.012, faces=2000, puff=0.008)
    rumple(m, cloth, "top", 3)
    bell_sleeves(m, "top", 3.6, 0.058, "trim", None)
    flounce(m, "top", 0.14, 0.44, 20, "trim")
    for a in (-24, -12, 0, 12, 24):
        daisy(m, cloth, on_chest(a, 1.150 + 0.0012 * abs(a)), 0.015, ("rose", "sun", "sky")[abs(a) // 12], "white", 5)
    for g in (-1, 1):
        crease(m, cloth, [oval(TORSO, 1.120 + dz, radians(a), 0.06) for a, dz in ((-32, 0.02), (0, 0), (32, 0.02))] if g > 0 else [oval(TORSO, 1.182, radians(a), 0.06) for a in (-32, 0, 32)], 0.0030, "trim", 1.0, 0.0022, 12, 1.0)


@part("top.peacetee")
def peacetee(m):
    """A tie-dyed tee with a peace sign, knotted at the hip."""
    first = len(m.faces)
    bodice(m, "top", 4, 0.022, grow=0.024, low=1.000, faces=2100, over=True)
    step = 0.046
    dyes = ("sky", "plum", "rose", "sun")
    for side, _ in SIDES:
        for k in range(12):
            m.cut(first, (0, 0, 0.980 + step * k), (side * 0.50, 0, 1), lambda p: p.x * side > 0)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        m.paints[n] = dyes[int((c.z + abs(c.x) * 0.50 - 0.612) / step) % 4]
    cloth = Cloth(m, first)
    peace(m, cloth, on_chest(0, 1.235), 0.070, "white")
    neckline(m, "plum")
    for side, _ in SIDES:
        cuff(m, side, 4, 0.028, 0.008, "plum", 0.008)
    hem(m, "plum", 0.998, 0.018, 0.053)
    knot = oval(TORSO, 1.010, radians(48), 0.062)
    m.ball(knot, (0.024, 0.020, 0.022), torso_weights(knot), "plum", ink=FINE)
    for x in (-0.030, 0.026):
        line = curve([knot, knot + Vector((x * 0.7, -0.012, -0.030)), knot + Vector((x, -0.010, -0.075))], 5)
        m.tube(line, [(w, 0.006) for w in (0.010, 0.018, 0.022, 0.024, 0.022, 0.012)], torso_weights(knot), ("rose", "sky")[x > 0], sides=8, ink=FINE)


@part("top.flowerrobe")
def flowerrobe(m):
    """An open flowered robe to the knee, fringed all round, over a plain camisole."""
    camisole(m, "white", edge="white")
    gap = radians(26)
    cloth = open_shell(m, "accent", 1.000, 1.418, 0.026, gap)
    angles = around(60, gap, 2 * pi - gap)

    def tail(z, a, g=0.0):
        return pleat(max(z, 0.66), a, 0.052 - 0.012 * smooth((1.0 - z) / 0.3) + g, 6)
    heights = [mix(1.035, 0.680, i / 8) for i in range(9)]
    first = len(m.faces)
    outer = [([tail(z, a) for a in angles], hang) for z in heights]
    inner = [([tail(z, a, -0.011) for a in angles], hang) for z in reversed(heights)]
    m.loft([*outer, *inner, outer[0]], "accent", closed=False, tone=[pleat_tone(6)] * 9 + [0.6] * 9 + [pleat_tone(6)])
    skirts = Cloth(m, first)
    bell_sleeves(m, "accent", 0.35, 0.066, "trim", None, 8, "trim", 0.026)
    for g in (-1, 1):
        edge = [oval(TORSO, z, g * gap, 0.026 + over_belt(z)) for z in (1.418, 1.34, 1.26, 1.18, 1.10, 1.045)]
        banding(m, cloth, edge, 0.0130, "trim", 1.0, 0.0060, 12)
        banding(m, skirts, [tail(z, g * gap, 0.006) for z in (1.034, 0.92, 0.80, 0.684)], 0.0130, "trim", 1.0, 0.0060, 12)
    binding(m, [oval(TORSO, 1.418, a, 0.024) for a in around(26, gap, 2 * pi - gap)], "trim", 0.0110)
    fringe(m, [tail(0.682, a, 0.002) for a in around(52, gap, 2 * pi - gap)], 0.085, hang, "trim")
    spots = ((60, 0.80, 0.050), (105, 0.90, 0.036), (128, 0.78, 0.046), (180, 0.82, 0.062), (-130, 0.78, 0.044), (-100, 0.90, 0.036), (-62, 0.79, 0.050), (152, 0.93, 0.030), (-150, 0.92, 0.030))
    for k, (a, z, s) in enumerate(spots):
        daisy(m, skirts, lambda x, y: tail(z + y, radians(a) + x / 0.26, 0.04), s, ("rose", "white", "sun")[k % 3], ("sun", "sun", "leather")[k % 3], 6, k)
        for g in (-1, 1):
            decal(m, skirts, lambda x, y: tail(z + y, radians(a) + x / 0.26, 0.04), [(g * s * 0.8, -s * 0.5), (g * s * 1.5, -s * 0.35), (g * s * 1.7, -s * 0.8), (g * s * 1.1, -s * 0.95)], "hemp")
    for k, (a, z, s) in enumerate(((180, 1.27, 0.052), (140, 1.17, 0.030), (-138, 1.18, 0.030), (52, 1.16, 0.030), (-54, 1.22, 0.030))):
        daisy(m, cloth, on_chest(a, z, 0.08), s, ("rose", "sun", "white")[k % 3], "leather" if k % 3 == 1 else "sun", 6, k)


@part("top.smock")
def smock(m):
    """An embroidered smock with full sleeves, gathered at the yoke, worn loose."""
    cloth = bodice(m, "top", 3, 0.016, grow=0.027, low=0.985, faces=1900, over=True)
    full_sleeves(m, "top", 1.6, 0.042, "trim")
    m.loft([([oval(TORSO, mix(1.05, 0.925, f), a, 0.054 + 0.032 * f + 0.008 * f * cos(12 * a) + g) for a in around(72)], lambda p: hang(p)) for f, g in ((0, 0), (0.33, 0), (0.66, 0), (1, 0), (1, -0.008), (0.3, -0.010))], "top", tone=[0.96, 0.98, 1, 1.02, 0.7, 0.5])
    low = Cloth(m, len(m.faces) - 432)
    binding(m, [oval(TORSO, 0.928, a, 0.084 + 0.008 * cos(12 * a)) for a in around(72)], "trim", 0.0055, weights=hang, closed=True)
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.265, 1.412, (v + 1) / 2), radians(u * mix(34, 40, (v + 1) / 2)), 0.05), "trim", 1.0, 0.0042, 9, 7, 0.002)
    for g in (-1, 1):
        butterfly(m, cloth, on_chest(g * 16, 1.320), 0.034, "sun", "white", -0.3 * g)
        for a, z in ((g * 26, 1.375), (g * 6, 1.285), (g * 29, 1.280)):
            daisy(m, cloth, on_chest(a, z), 0.011, "white", "sun", 5)
        for a in (6, 14, 22, 30):
            crease(m, cloth, [oval(TORSO, z, radians(g * a), 0.06) for z in (1.260, 1.215, 1.150)], 0.0036, "top", 0.80, 0.0016, 6, 0.3)
    crease(m, cloth, [oval(TORSO, z, 0, 0.06) for z in (1.408, 1.370, 1.330)], 0.0026, "trim", 0.55, 0.0068, 6, 1.0)
    neckline(m, "top", 0.010)
    ties(m, 1.385)


@part("top.afghan")
def afghan(m):
    """A straight suede coat, shaggy at every edge and stitched with flowers, over a rolled neck."""
    under_ = bodice(m, "top", 3, 0.004, grow=0.002, low=1.012, faces=1300, folds=False)
    ring(m, (0, 0.046, 1.452), 0.066, 0.062, 0.017, only("Spine2"), "top", n=26, tall=0.022)
    low = 0.760
    gap = lambda z: radians(mix(17, 20, smooth((1.0 - z) / 0.24)))
    cloth = coat_body(m, low, gap)
    winter_sleeves(m)
    for side, _ in SIDES:
        crease(m, cloth, [on_coat(z, side * radians(96), 0.04) for z in (1.16, 1.00, low + 0.01)], 0.0019, "accent", 0.66, 0.0014, 10, 1.0)
    crease(m, cloth, [on_coat(z, pi, 0.04) for z in (0.98, low + 0.10, low + 0.005)], 0.0050, "accent", 0.46, 0.0018, 8, 0.8)

    def shag(line, weights, thick):
        """Fleece: one lumpy roll, rather than many hairs."""
        fine = curve(line, max(int(sum((b - a).length for a, b in zip(line, line[1:])) / 0.020), 6))
        m.tube(fine, [thick * (1 + 0.13 * sin(i * 2.1) + 0.10 * sin(i * 5.3 + 1)) for i in range(len(fine))], [weights(p) for p in fine], "white", sides=9, ink=FINE, tone=lambda p: 0.94 + 0.06 * sin(p.x * 240 + p.z * 190 + p.y * 210))
    for g in (-1, 1):
        shag([on_coat(z, g * gap(z)) for z in (1.400, 1.33, 1.25, 1.17, 1.09, 1.01, 0.93, 0.85, low + 0.005)], coat_weights, 0.021)
    shag([on_coat(low + 0.002, a) for a in around(26, gap(low), 2 * pi - gap(low))], coat_weights, 0.022)
    shag([mantle(a, 0.20, 0.006) for a in around(16, radians(22), radians(338))], mantle_weights, 0.030)
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        way = facing(path[8] - path[7])
        shag([path[8] + way @ Vector(((radii[8] + 0.028) * cos(t), (radii[8] + 0.028) * sin(t), 0)) for t in [*around(12), 0.0]], lambda p: weights[8], 0.020)
        for k, (a, z, s) in enumerate(((44, 1.26, 0.034), (40, 1.15, 0.026))):
            daisy(m, cloth, on_chest(side * a, z, 0.08), s, ("rose", "sun")[k], ("sun", "leather")[k], 6, k)
            for g in (-1, 1):
                decal(m, cloth, on_chest(side * a, z, 0.08), [(g * s * 0.8, -s * 0.4), (g * s * 1.4, -s * 0.2), (g * s * 1.7, -s * 0.7), (g * s * 1.1, -s * 0.9)], "hemp")
        for a, z, s in ((60, 0.87, 0.040), (130, 0.87, 0.040)):
            daisy(m, cloth, lambda x, y: on_coat(z + y, side * radians(a) + x / 0.21, 0.04), s, "sky" if a == 60 else "rose", "sun", 6)
    sunburst(m, cloth, on_chest(180, 1.240, 0.08), 0.066)


@part("bottom.patchbells")
def patchbells(m):
    """Wide flares with a pieced panel let into each leg."""
    cloth = hips_and_legs(m, [(0.930, .088), (0.860, .092), (0.760, .086), (0.660, .077), (0.560, .072), (0.470, .076), (0.380, .090), (0.280, .108), (0.180, .124), (0.095, .134)], 2800)
    leg_creases(m, cloth, 0.14)
    seams(m, cloth, 0.11, 1.6)
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        ring(m, down_leg(side, 0.095) + Vector((side * 0.004, 0, 0)), 0.132, 0.132, 0.006, weigh, "trim", n=30, ink=FINE, tall=0.012)
        # A wedge let into the outer seam, in four scraps.
        for k, paint in enumerate(("rose", "sun", "sky", "accent")):
            top, low = 0.440 - 0.080 * k, 0.365 - 0.080 * k
            wide = lambda z: 52 * (0.45 - z) / 0.33 + 6
            patch(m, cloth, lambda u, v: on_leg(side, mix(low, top, (v + 1) / 2), 88 + u * wide(mix(low, top, (v + 1) / 2)), 0.19), paint, 1.0, 0.0036, 6, 3, 0.0016)
        for k, (z, a, paint) in enumerate(((0.700, 10, "rose"), (0.545, -14, "sun"))):
            place = lambda x, y: on_leg(side, z + y, side * a + degrees(x / 0.085), 0.13)
            decal(m, cloth, place, [(0.034 * bend(sin(t), 6), 0.034 * bend(cos(t), 6)) for t in around(16)], paint)
            (daisy(m, cloth, lambda x, y: place(x, y) , 0.024) if (k + (side > 0)) % 2 else decal(m, cloth, place, heart_shape(0.024), "white", lift=0.0040))
    belt(m)


@part("bottom.sunskirt")
def sunskirt(m):
    """A sweeping skirt dyed like a sunset, the sun and moon riding round it."""
    bands = ("sun", "sun", "band", "band", "rose", "rose", "plum", "plum", "bottom", "bottom")
    dye = lambda z, a: bands[min(int((1.046 - z) / 0.0876), 9)]
    skirt_, place = gown(m, 0.170, "bottom", 9, 0.10, 0.015, step=0.0438, dye=dye, wave=0.013, hem=((0.010, 0.010, "metal"),))
    sunburst(m, skirt_, on_skirt(place, 12, 0.560), 0.092)
    crescent(m, skirt_, on_skirt(place, -72, 0.560), 0.078, "metal")
    sunburst(m, skirt_, on_skirt(place, 180, 0.560), 0.092)
    crescent(m, skirt_, on_skirt(place, 100, 0.560), 0.078, "metal")
    for k in range(18):
        star(m, skirt_, on_skirt(place, k * 20, 0.270 + 0.045 * (k % 2)), 0.018, "metal" if k % 2 else "white", 4, 0.30)
    waistband(m, "metal", 1.034, 0.018, 0.008, 1.0, False)


@part("bottom.cutoffs")
def cutoffs(m):
    """Denim shorts to the knee, frayed at the hem and stitched with flowers."""
    cloth = hips_and_legs(m, [(0.930, .094), (0.860, .101), (0.780, .102), (0.700, .101), (0.630, .102)], 1900)
    seams(m, cloth, 0.65, 1.6)
    bare_legs(m, 0.70)
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        ring_ = [down_leg(side, 0.632) + Vector((side * 0.004 + 0.100 * sin(t), -0.100 * cos(t), 0)) for t in around(30)]
        fringe(m, ring_, 0.030, weigh, "white", 0.0052)
        for a, z, s, paint in ((20, 0.720, 0.034, "rose"), (48, 0.780, 0.026, "sun"), (70, 0.700, 0.024, "white")):
            daisy(m, cloth, lambda x, y: on_leg(side, z + y, a + degrees(x / 0.10), 0.14), s, paint, "leather" if paint == "sun" else "sun", 6)
        crease(m, cloth, [on_leg(side, z, a, 0.14) for z, a in ((0.660, 6), (0.690, 30), (0.735, 44), (0.755, 66))], 0.0048, "hemp", 1.0, 0.0022, 12, 0.6)
        patch(m, cloth, lambda u, v: oval(HIPS, 0.945 + 0.036 * v - 0.008 * (1 - abs(u)) * (v < -0.9), pi - side * radians(38 + 17 * u), 0.05), "bottom", 1.06, 0.0050, 4, 4, 0.0022)
    peace(m, cloth, lambda x, y: oval(HIPS, 0.945 + y, pi - radians(38) + x / 0.15, 0.05), 0.024, "white", 0.0085)
    belt(m)


@part("bottom.harem")
def harem(m):
    """Loose gathered trousers, printed at the ankle, with a broad soft waist."""
    folds = lambda p: 0.0 if p.z > 0.98 else 0.0060 * smooth((0.98 - p.z) / 0.2) * sin(8 * atan2(p.x - down_leg(1 if p.x > 0 else -1, p.z).x, 0.02 - p.y) + p.z * 6)
    cloth = hips_and_legs(m, [(0.930, .112), (0.860, .126), (0.760, .134), (0.660, .134), (0.560, .130), (0.460, .124), (0.360, .114), (0.280, .098), (0.210, .072), (0.170, .056)], 2700, folds=folds)
    for side, _ in SIDES:
        weigh = leg_weights(*leg(side))
        for a in (-30, 10, 50, 92, 134, 178):
            crease(m, cloth, [on_leg(side, z, a, 0.18) for z in (0.40, 0.29, 0.195)], 0.0056, "bottom", 0.74, 0.0016, 8, 0.3)
            crease(m, cloth, [on_leg(side, z, a + 12, 0.18) for z in (0.95, 0.82, 0.68)], 0.0050, "bottom", 0.78, 0.0016, 8, 0.3)
        ring(m, down_leg(side, 0.158) + Vector((side * 0.003, 0, 0)), 0.060, 0.060, 0.014, weigh, "trim", n=26, tall=0.024, ink=FINE)
        for k, a in enumerate(range(-150, 210, 60)):
            paisley(m, cloth, lambda x, y: on_leg(side, 0.470 + 0.13 * (k % 2) + y, a + degrees(x / 0.13), 0.18), 0.040, ("trim", "white", "accent"), (-1) ** k, 0.3, 0.0070)
    shins(m, ((0.20, .046), (0.15, .042), (0.10, .040)))
    waistband(m, "trim", 1.024, 0.034, 0.010, 1.0, False)
    for k in range(16):
        a = k * pi / 8
        m.ball(oval(SKIRT, 0.985, a, 0.026), (0.0070, 0.0070, 0.0070), only("Hips"), "metal", sides=7, rows=4, ink=0.0016)


@part("bottom.fringeskirt")
def fringeskirt(m):
    """A suede skirt buttoned down the front, long fringe swinging at the knee."""
    skirt_, place = gown(m, 0.690, "bottom", 6, slim=0.034, turns=10, tone=lambda p: 1.0, hem=((0.008, 0.008, "bottom"),))
    fringe(m, [place(0.690, a, 0.003) for a in around(66)], 0.150, swing, "bottom", 0.0070)
    for z in (0.985, 0.925, 0.865, 0.805, 0.745):
        button(m, skirt_, place(z, 0, 0.006), "metal", 0.0115, 0.005)
    for g in (-1, 1):
        stitches(m, skirt_, [place(z, g * radians(7), 0.006) for z in (1.01, 0.86, 0.715)], "lace", 1.0, 0.016, 0.0018)
        patch(m, skirt_, lambda u, v: place(0.905 + 0.048 * v, g * radians(44 + 18 * u), 0.006), "bottom", 1.08, 0.0060, 5, 4, 0.0022)
        daisy(m, skirt_, lambda x, y: on_skirt(place, g * 44, 0.905)(x, y), 0.030, "rose", "sun", 6)
        crease(m, skirt_, [place(z, g * radians(90), 0.006) for z in (1.01, 0.86, 0.71)], 0.0022, "bottom", 0.62, 0.0014, 8, 1.0)
    belt(m)


@part("bottom.stripeflares")
def stripeflares(m):
    """Flares striped from hip to hem, over a wide belt."""
    first = len(m.faces)
    cloth = hips_and_legs(m, [(0.930, .088), (0.860, .092), (0.760, .086), (0.660, .077), (0.560, .072), (0.470, .076), (0.380, .090), (0.280, .108), (0.180, .124), (0.095, .134)], 2600, folds=None)
    m.cut(first, (0, 0, 0.88), (0, 0, 1), lambda p: True)
    # Cut like the gores of a ball round each leg, so stripes widen with the flare.
    for side, _ in SIDES:
        c = down_leg(side, 0.5)
        for k in range(6):
            t = k * pi / 6
            m.cut(first, (c.x + side * 0.004, 0.020, 0.5), (cos(t), sin(t), 0), lambda p: p.x * side > 0 and p.z < 0.88)
    paints = ("trim", "bottom", "accent", "bottom")
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        if c.z < 0.88:
            side = 1 if c.x > 0 else -1
            t = atan2(c.y - 0.020, (c.x - down_leg(side, 0.5).x - side * 0.004)) + pi / 2
            m.paints[n] = paints[int((t % (2 * pi)) / (pi / 6)) % 4]
    for side, _ in SIDES:
        ring(m, down_leg(side, 0.095) + Vector((side * 0.004, 0, 0)), 0.132, 0.132, 0.006, leg_weights(*leg(side)), "bottom", n=30, ink=FINE, tall=0.012)
    belt(m)


# --- hippie hats and headbands ----------------------------------------------------------------

def flowers_on(m, tape, spots, kinds=("rose", "sun", "white")):
    """Blossoms and leaves sewn to a hat at (bearing, elevation, lift, size)."""
    for k, (a, e, lift, s) in enumerate(spots):
        p = hair_at(a, e, lift)
        out = (p - SKULL).normalized()
        for g in (-1, 1):
            leaf(m, p - out * 0.004, out, facing(out) @ Vector((g, -0.5, 0)), s * 1.7, s * 0.40, "hemp")
        blossom(m, p, out, s, kinds[k % len(kinds)], "metal" if kinds[k % len(kinds)] != "sun" else "leather", 6, 0.7 * k)


@part("hat.floppy")
def floppy(m):
    """A great soft felt hat, its brim rising and falling, with a scarf tied round."""
    crown(m, "hat", 24, 24, 24, 0.070, 0.030, shape=lambda a, f: -0.020 * smooth((f - 0.70) / 0.25) * abs(cos(a)) + 0.004 * sin(3 * a) * f)
    round_brim(m, "hat", 24, 0.270, lambda a, f: 0.012 - 0.050 * f ** 1.6 + 0.034 * f * f * sin(3 * a + 0.9) + 0.014 * f * f * sin(5 * a), 84, "hat")
    hat_band(m, 27, 0.076, "band", 0.024, 0.014)
    knot = hair_at(118, 27, 0.088) + Vector((0, 0, 0.014))
    out = (knot - SKULL).normalized()
    m.ball(knot, (0.024, 0.024, 0.022), H, "band", ink=FINE)
    for g in (-1, 1):
        end = [knot, knot + out * 0.050 + Vector((0, g * 0.020, -0.006)), knot + out * 0.110 + Vector((0, g * 0.040, -0.040)), knot + out * 0.180 + Vector((0, g * 0.052, -0.110))]
        m.tube(curve(end, 8), [(w, 0.005) for w in (0.010, 0.018, 0.024, 0.027, 0.028, 0.028, 0.028, 0.027, 0.024)], H, "band", sides=8, ink=FINE, across=(0, 1, 0))
    flowers_on(m, None, ((52, 29, 0.096, 0.034), (34, 28, 0.094, 0.024)))


@part("hat.sunhat")
def sunhat(m):
    """A wide straw hat ringed with daisies and sunflowers."""
    weave = lambda p: 0.93 + 0.09 * cos(p.z * 520) * (1 if p.z > 1.80 else 0)
    crown(m, "hat", 24, 24, 24, 0.068, 0.024, tone=weave, rings=16)
    brim, straw_ = round_brim(m, "hat", 24, 0.250, lambda a, f: 0.010 - 0.030 * f + 0.010 * f * sin(2 * a + 0.5), 72, "wood")
    for f in (0.25, 0.45, 0.65, 0.85):
        for a in range(0, 360, 60):
            crease(m, straw_, [brim(radians(a + b), f, 0.03) for b in (0, 20, 40, 60)], 0.0024, "hat", 0.76, 0.0016, 8, 1.0)
    hat_band(m, 26, 0.072, "band", 0.015, 0.010)
    for k, a in enumerate(range(0, 360, 30)):
        p = hair_at(a, 26, 0.090) + Vector((0, 0, 0.012 + 0.006 * (k % 2)))
        out = (p - SKULL).normalized()
        for g in (-1, 1):
            leaf(m, p - out * 0.004, out, facing(out) @ Vector((g, 0.4 * (-1) ** k, 0)), 0.046, 0.011, "hemp")
        blossom(m, p, out, 0.032 if k % 3 == 0 else 0.024, "sun" if k % 3 == 0 else "white", "leather" if k % 3 == 0 else "metal", 9 if k % 3 == 0 else 7, k)


@part("hat.daisychain")
def daisychain(m):
    """Daisies threaded stem through stem; it goes with any hair."""
    spot_ = lambda a, lift=0.078: hair_at(a, 33 - 11 * cos(radians(a)), lift)
    stem = [spot_(a, 0.072 + 0.003 * cos(radians(a) * 20)) for a in range(0, 360, 8)]
    m.tube([*stem, stem[0]], [0.0052] * 46, H, "hemp", sides=6, ends=(False, False), ink=0.0020, tone=0.88)
    for k, a in enumerate(range(0, 360, 24)):
        p = spot_(a)
        out = (p - SKULL).normalized()
        blossom(m, p, out, 0.036 if k % 2 == 0 else 0.028, "white", "metal", 9, 0.5 * k)
        leaf(m, spot_(a + 12, 0.074), out, facing(out) @ Vector((1, 0.7 * (-1) ** k, 0)), 0.036, 0.009, "hemp")


@part("hat.beadband")
def beadband(m):
    """A braided leather band low on the brow, strings of beads swinging by the ears."""
    line = lambda a: mix(23, -4, smooth(turn(a) / pi))
    for g in range(3):
        cord = [hair_at(degrees(a), line(a), 0.090 + 0.0055 * cos(a * 26 + g * 2 * pi / 3)) + Vector((0, 0, 0.0095 * sin(a * 26 + g * 2 * pi / 3))) for a in around(156)]
        m.tube([*cord, cord[0]], [0.0066] * 157, H, "leather", sides=5, ends=(False, False), ink=0.0018, tone=1.0 + 0.12 * g)
    p = hair_at(0, line(0), 0.104)
    m.ball(p, (0.022, 0.009, 0.022), H, "metal", sides=14, rows=6, ink=0.0020)
    m.ball(p + Vector((0, -0.007, 0)), (0.013, 0.006, 0.013), H, "sky", sides=10, rows=5, ink=0.0014)
    for side, _ in SIDES:
        for j, (a, long) in enumerate(((76, 6), (84, 8), (92, 5))):
            root = hair_at(side * a, line(radians(a)), 0.100)
            m.tube([root, root - Vector((0, 0, 0.022 * long + 0.01))], [0.0026] * 2, H, "leather", sides=5, ink=0.0012)
            for k in range(long):
                m.ball(root - Vector((0, 0, 0.016 + 0.022 * k)), (0.0095, 0.0095, 0.0100), H, ("sky", "white", "rose", "wood")[(k + j) % 4], sides=8, rows=5, ink=0.0016)
            end = root - Vector((0, 0, 0.022 * long + 0.006))
            leaf(m, end, Vector((side, 0, 0)), Vector((0, 0.15 * (j - 1), -1)), 0.058, 0.012, "white" if j != 1 else "accent")


@part("hat.headwrap")
def headwrap(m):
    """A broad printed scarf wound round the head and knotted at the front; it goes with any hair."""
    line = lambda a: mix(34, -2, smooth(turn(a) / pi))
    n = 88
    first = len(m.faces)
    rows = ((-0.042, -0.014), (-0.040, 0.006), (-0.022, 0.013), (-0.006, 0.007), (0.010, 0.014), (0.028, 0.012), (0.044, 0.004), (0.046, -0.016))
    m.loft([([hair_at(degrees(a), line(a), 0.056 + g) + Vector((0, 0, dz * (1 - 0.35 * smooth((cos(a) - 0.75) / 0.25)))) for a in around(n)], H) for dz, g in rows], "band", tone=[0.7, 0.9, 1.0, 0.82, 1.0, 1.0, 0.9, 0.7])
    wrap = Cloth(m, first)
    for k in range(22):
        a = 26 + k * 308 / 21
        place = lambda x, y: hair_at(a + degrees(x / 0.31), line(radians(a)), 0.082) + Vector((0, 0, y + (0.022 if k % 2 else -0.024)))
        daisy(m, wrap, place, 0.017, "white" if k % 3 else "trim", "metal", 6, k)
    knot = hair_at(0, 36, 0.076)
    m.ball(knot, (0.034, 0.026, 0.038), H, "band", ink=FINE)
    for g in (-1, 1):
        crease(m, wrap, [hair_at(g * a, line(radians(a)), 0.092) + Vector((0, 0, z)) for a, z in ((7, 0.0), (20, 0.006), (36, 0.002))], 0.0060, "band", 0.72)
        ear = curve([knot, knot + Vector((g * 0.038, -0.010, 0.040)), knot + Vector((g * 0.072, 0.000, 0.090)), knot + Vector((g * 0.082, 0.012, 0.132))], 7)
        m.tube(ear, [(w, 0.009) for w in (0.012, 0.024, 0.032, 0.036, 0.034, 0.026, 0.015, 0.003)], H, "band", sides=9, ink=FINE, across=(0.8, 0, -0.6 * g))


@part("hat.butterflies")
def butterflies(m):
    """Enamel butterflies clipped through the hair; they go with any hair."""
    for k, (a, e, s, paint) in enumerate(((44, 34, 0.062, "sky"), (62, 14, 0.046, "rose"), (24, 52, 0.044, "sun"), (-58, 30, 0.050, "plum"), (-38, 50, 0.038, "sky"), (150, 30, 0.056, "rose"), (-150, 38, 0.048, "sun"))):
        p = hair_at(a, e, 0.076)
        out = (p - SKULL).normalized()
        turned_ = facing(out) @ Matrix.Rotation(0.5 * (-1) ** k, 3, "Z")
        for g in (-1, 1):
            for pts, tone in ((((0.02, 0.05), (0.20, 0.55), (0.55, 0.90), (0.95, 0.88), (1.02, 0.55), (0.75, 0.15), (0.30, 0.0)), 1.0), (((0.02, -0.02), (0.35, 0.00), (0.72, -0.12), (0.76, -0.45), (0.48, -0.72), (0.20, -0.50)), 0.88)):
                # The wings stand up a little from the hair.
                rim = [p + turned_ @ Vector((g * s * x, s * y, 0.006 + s * 0.42 * x)) for x, y in pts]
                up = turned_ @ Vector((-g * 0.38, 0, 0.92)) * 0.0040
                m.loft([(rim, H), ([q + up for q in rim], H)], paint, ends=(True, True), tone=tone, ink=0.0022)
                mid = sum(rim, Vector()) / len(rim) + up * 1.6
                m.ball(mid, (s * 0.15, s * 0.15, 0.0016), H, "white", facing(up), sides=8, rows=3, ink=0)
        m.tube([p + turned_ @ Vector((0, s * y, 0.010)) for y in (0.55, 0.15, -0.30, -0.62)], [0.0035, 0.0058, 0.0052, 0.0022], H, "leather", sides=7, ink=0.0014)
        for g in (-1, 1):
            m.tube([p + turned_ @ Vector((g * s * x, s * y, 0.012)) for x, y in ((0.02, 0.50), (0.10, 0.80), (0.24, 0.98))], [0.0016] * 3, H, "leather", sides=5, ink=0)


@part("hat.newsboy")
def newsboy(m):
    """A slouchy baker-boy cap in eight pieces, with a button and a short peak."""
    sag = lambda a, f: 0.046 * sin(pi * min(f * 1.25, 1)) ** 0.8 * (1 + 0.20 * sin(a + 0.8)) - 0.0050 * (1 - abs(sin(4 * a))) ** 3
    line, cloth = crown(m, "hat", 26, 20, 6, 0.040, 0.010, shape=sag, n=64, rings=14)
    for k in range(8):
        a = k * 45
        crease(m, cloth, [over_hat(a, e, 0.16) for e in (32, 48, 64, 80)], 0.0024, "hat", 0.62, 0.0016, 10, 1.0)
    foot = [hair_at(degrees(a), line(a), 0.046) for a in around(48)]
    m.tube([*foot, foot[0]], [(0.012, 0.017)] * 49, H, "band", sides=8, ends=(False, False), ink=FINE)
    peak = lambda a, f, g=0.0: hair_at(degrees(a), 25, mix(0.040, 0.196 - 0.085 * (a / radians(54)) ** 2, f)) + Vector((0, 0, -0.052 * f ** 1.5 - 0.014 + g))
    angles = [radians(-54 + 108 * i / 20) for i in range(21)]
    m.loft([*[([peak(a, f) for a in angles], H) for f in (0, 0.35, 0.7, 1.0)], *[([peak(a, f, -0.010) for a in angles], H) for f in (1.0, 0.6, 0.0)]], "hat", closed=False, tone=[0.8, 0.95, 1.02, 1.05, 0.6, 0.6, 0.6])
    top = hair_at(0, 88, 0.046) + Vector((0, 0, 0.014))
    m.ball(top, (0.017, 0.017, 0.010), H, "band", sides=12, rows=5, ink=0.0022)
    p, out, _ = cloth.on(over_hat(48, 40, 0.18), 0.003)
    m.ball(p, (0.026, 0.026, 0.004), H, "sun", facing(out), sides=16, rows=4, ink=0.0020)
    # A peace badge.
    badge = Cloth(m, len(m.faces) - 60)
    turned_ = facing(out)
    peace(m, badge, lambda x, y: p + turned_ @ Vector((x, y, 0.03)), 0.019, "leather", 0.0022)


@part("hat.crochethat")
def crochethat(m):
    """A crocheted cloche in rounds of colour, its brim scalloped, a flower at the side."""
    n = 72
    first = len(m.faces)
    line, cloth = crown(m, "hat", 24, 14, 2, 0.064, 0.014, n=n, rings=20, shape=lambda a, f: 0.0032 * cos(a * 36) * cos(f * 20 * pi) * (1 - f))
    for row in range(20):
        paint = ("hat", "hat", "white", "rose", "sun", "white", "accent")[row % 7]
        for k in range(n):
            m.paints[first + row * n + k] = paint
    frill = lambda a, f, g=0.0: hair_at(degrees(a), line(a), 0.066 + 0.050 * f + 0.006 * f * cos(a * 18) + g) + Vector((0, 0, -0.030 * f - 0.004 * cos(a * 18) * f))
    m.loft([([frill(a, f, g) for a in around(108)], H) for f, g in ((0, 0), (0.5, 0), (1, 0), (1, -0.008), (0, -0.010))], "hat", tone=[0.86, 1.0, 1.06, 0.7, 0.5])
    binding(m, [frill(a, 1.0) for a in around(108)], "white", 0.0056, weights=lambda p: H, closed=True)
    flowers_on(m, None, ((44, 26, 0.088, 0.042),), ("white",))


@part("hat.circlet")
def circlet(m):
    """A fine gold chain across the brow with the moon hanging from it; it goes with any hair."""
    line = lambda a: 27 - 9 * cos(a) ** 2 * (cos(a) > 0) - 12 * smooth(turn(a) / pi)
    chain = [hair_at(degrees(a), line(a), 0.088) for a in around(72)]
    m.tube([*chain, chain[0]], [0.0044] * 73, H, "metal", sides=6, ends=(False, False), ink=0.0018)
    for k, a in enumerate(range(-90, 91, 18)):
        if a:
            m.ball(hair_at(a, line(radians(a)), 0.092), 0.0085, H, ("white", "sky")[k % 2], sides=8, rows=5, ink=0.0016)
    p = hair_at(0, line(0), 0.094) - Vector((0, 0, 0.036))
    outer = [p + Vector((0.034 * sin(t), 0, 0.034 * -cos(t))) for t in around(15, radians(-128), radians(128))]
    inner = [p + Vector((0.026 * sin(t), 0, 0.012 - 0.026 * cos(t))) for t in around(15, radians(-122), radians(122))]
    m.loft([([a, b, b + Vector((0, -0.007, 0)), a + Vector((0, -0.007, 0))], H) for a, b in zip(outer, inner)], "metal", ends=(True, True), ink=0.0020)
    m.ball(p + Vector((0, -0.004, 0.018)), 0.0095, H, "sky", sides=9, rows=6, ink=0.0016)
    m.tube([p + Vector((0, -0.003, 0.028)), p + Vector((0, 0, 0.038))], [0.0026] * 2, H, "metal", sides=5, ink=0.0012)


# --- hippie glasses, earrings and paint -------------------------------------------------------

def shaped_glasses(m, shape, lens="rose", paint="metal", thick=0.0060):
    """Tinted glasses of any outline: `shape(t)` gives x and z from the middle of the eye, x outward."""
    n = 48
    for side, _ in SIDES:
        rim = []
        for t in around(n):
            x, z = shape(t)
            x, z = side * (EYE[0] + x), EYE[1] - 0.004 + z
            rim.append((x, z, on_face(max(min(x, 0.170), -0.170), z, 0).y))
        depth = min(y for _, _, y in rim) - 0.018
        rim = [Vector((x, mix(y - 0.018, depth, 0.72), z)) for x, z, y in rim]
        m.tube([*rim, rim[0]], [thick] * (n + 1), H, paint, sides=8, ends=(False, False), ink=0.0022, across=(0, 1, 0))
        middle = Vector((side * EYE[0], sum(p.y for p in rim) / n - 0.004, EYE[1] - 0.004))
        inner = [middle.lerp(p, 0.55) for p in rim]
        m.add([middle, *inner, *rim], [*[(0, 1 + k, 1 + (k + 1) % n) for k in range(n)], *[(1 + k, 1 + n + k, 1 + n + (k + 1) % n, 1 + (k + 1) % n) for k in range(n)]], H, lens, lambda p: mix(0.84, 1.0, smooth((EYE[1] + 0.05 - p.z) / 0.09)), 0)
        for x, w in ((-0.032, 0.0090), (-0.014, 0.0042)):
            m.add([middle + Vector((x + dx, -0.006, dz)) for dx, dz in ((0.014, 0.036), (0.014 + w, 0.036), (w, 0.010), (0, 0.010))], [(0, 1, 2, 3)], H, "glint", 1.0, 0)
        hinge = max(rim, key=lambda p: p.x * side)
        m.tube(curve([hinge, Vector((side * 0.216, -0.040, 1.654)), Vector((side * 0.236, 0.050, 1.664)), Vector((side * 0.238, 0.082, 1.640))], 8), [0.0048] * 9, H, paint, sides=8, ink=0.0020)
    y = on_face(0, 1.650, 0.018).y
    m.tube(curve([(-0.036, y + 0.002, 1.646), (0, y - 0.006, 1.656), (0.036, y + 0.002, 1.646)], 6), [0.0050] * 7, H, paint, sides=8, ink=0.0020)


@part("face.heartshades")
def heartshades(m):
    """Heart-shaped glasses, looking at the world through rose."""
    shaped_glasses(m, lambda t: (0.0042 * 16 * sin(t) ** 3, 0.0048 * (13 * cos(t) - 5 * cos(2 * t) - 2 * cos(3 * t) - cos(4 * t)) + 0.006), "rose", "band")


@part("face.bigshades")
def bigshades(m):
    """Huge round glasses, fading downward."""
    shaped_glasses(m, lambda t: (0.074 * sin(t) + 0.006, 0.074 * cos(t)), "plum", "white", 0.0085)


@part("face.daisyshades")
def daisyshades(m):
    """Round glasses whose frames are daisies."""
    shaped_glasses(m, lambda t: (0.048 * sin(t), 0.048 * cos(t)), "sun", "metal", 0.0050)
    for side, _ in SIDES:
        for k in range(12):
            t = k * pi / 6 + 0.2
            x, z = side * EYE[0] + 0.065 * sin(t), EYE[1] - 0.004 + 0.065 * cos(t)
            y = on_face(max(min(x, 0.165), -0.165), z, 0).y - 0.020
            low = on_face(side * (EYE[0] - 0.03), EYE[1], 0).y - 0.020
            m.ball((x, mix(y, low, 0.65), z), (0.0140, 0.0050, 0.0220), H, "white", Matrix.Rotation(t, 3, "Y"), sides=9, rows=5, ink=0.0022)


@part("face.hoops")
def hoops(m):
    """Great gold hoops with beads and a feather."""
    for side, _ in SIDES:
        c = Vector((side * 0.236, 0.050, 1.505))
        hoop = [c + Vector((0, 0.040 * sin(a), 0.044 * cos(a))) for a in around(26)]
        m.tube([*hoop, hoop[0]], [0.0040] * 27, H, "metal", sides=6, ends=(False, False), ink=0.0018)
        for k, a in enumerate((140, 160, 180, 200, 220)):
            m.ball(c + Vector((0, 0.040 * sin(radians(a)), 0.044 * cos(radians(a)))), 0.0082, H, ("sky", "white", "rose", "white", "sky")[k], sides=8, rows=5, ink=0.0014)
        for g, long in ((-0.6, 0.058), (0, 0.076), (0.6, 0.058)):
            leaf(m, c - Vector((0, -0.010 * g, 0.050)), Vector((side, 0, 0)), Vector((0, 0.45 * g, -1)), long, 0.012, "accent" if g else "white")


@part("face.leafrings")
def leafrings(m):
    """Hemp leaves in gold, hung from the ears."""
    for side, _ in SIDES:
        c = Vector((side * 0.236, 0.050, 1.538))
        m.ball(c, 0.0070, H, "metal", sides=8, rows=5, ink=0.0014)
        m.tube([c, c - Vector((0, 0, 0.018))], [0.0024] * 2, H, "metal", sides=5, ink=0.0012)
        hemp_leaf(m, c - Vector((0, 0, 0.034)), Vector((side, -0.6, 0)), Vector((0, 0, -1)), 0.056, "metal", None, 1.0)


@part("face.petals")
def petals(m):
    """Flowers and dots painted on the cheeks."""
    def flat(x, z, r, outline, paint, lift):
        fill(m, [(x + r * u, z + r * v) for u, v in outline], paint, lift)
    for g in (-1, 1):
        x, z = g * 0.138, 1.558
        flat(x, z, 0.022, petal_ring(5, 1.0, 0.42, 0.6, 0.3 * g, 6), "rose" if g > 0 else "sky", 0.0046)
        flat(x, z, 0.0068, disc(1.0, 12), "sun", 0.0062)
        for u, v, r in ((-0.030, 0.010, 0.0042), (-0.024, -0.014, 0.0034), (0.018, 0.026, 0.0036)):
            flat(x + g * u, z + v, r, disc(1.0, 10), "white", 0.0046)
    # One on the brow.
    flat(0.0, 1.700, 0.0070, disc(1.0, 12), "sky", 0.0046)


# --- hippie necklaces, bags and shawls --------------------------------------------------------

def strand(m, low, wide=34, out=0.040, count=26):
    """The line of a necklace that hangs to height `low`."""
    half = curve([Vector((0, 0.126, 1.462)), Vector((0.074, 0.108, 1.462)), Vector((0.098, 0.046, 1.450)), oval(TORSO, 1.395, radians(wide), out), oval(TORSO, mix(1.395, low, 0.60), radians(wide * 0.72), out), oval(TORSO, mix(1.395, low, 0.92), radians(wide * 0.34), out), oval(TORSO, low, 0, out)], count)
    return [*half, *(Vector((-p.x, p.y, p.z)) for p in reversed(half[1:-1]))]


def threaded(m, line, size, paints, step, cord="leather"):
    """Beads on a cord, set `step` apart."""
    m.tube([*line, line[0]], [0.0026] * (len(line) + 1), [torso_weights(p) for p in [*line, line[0]]], cord, sides=5, ends=(False, False), ink=0.0014)
    far, k = 0.0, 0
    for a, b in zip(line, line[1:]):
        far += (b - a).length
        if far >= step:
            far = 0.0
            if b.y < 0.04:
                m.ball(b, size * (1.25 if k % 5 == 0 else 1.0), torso_weights, paints[k % len(paints)], sides=8, rows=5, ink=0.0016)
            k += 1


@part("extra.lovebeads")
def lovebeads(m):
    """Three strings of love beads, each longer than the last."""
    threaded(m, strand(m, 1.310, 30, 0.036, 40), 0.0078, ("rose", "white"), 0.018)
    threaded(m, strand(m, 1.235, 36, 0.042, 48), 0.0085, ("sky", "sun", "white"), 0.020)
    threaded(m, strand(m, 1.150, 42, 0.048, 56), 0.0095, ("wood", "wood", "accent"), 0.022)


@part("extra.peacechain")
def peacechain(m):
    """A big peace sign on a leather thong."""
    line = strand(m, 1.268, 32, 0.042)
    m.tube([*line, line[0]], [0.0042] * (len(line) + 1), [torso_weights(p) for p in [*line, line[0]]], "leather", sides=6, ends=(False, False), ink=0.0018)
    c, chest = oval(TORSO, 1.222, 0, 0.044), only("Spine2")
    m.ball(oval(TORSO, 1.270, 0, 0.044), 0.0095, chest, "sky", sides=9, rows=5, ink=0.0016)
    ring_ = [c + Vector((0.040 * sin(t), 0, 0.040 * cos(t))) for t in around(28)]
    m.tube([*ring_, ring_[0]], [0.0058] * 29, chest, "metal", sides=7, ends=(False, False), ink=0.0022, across=(0, 1, 0))
    for a in (0, 180, 135, 225):
        m.tube([c, c + Vector((0.039 * sin(radians(a)), 0, 0.039 * cos(radians(a))))], [0.0050] * 2, chest, "metal", sides=7, ink=0.0020)


@part("extra.crystal")
def crystal(m):
    """An amethyst point wrapped in gold wire, with two small moons."""
    line = strand(m, 1.262, 30, 0.042)
    m.tube([*line, line[0]], [0.0034] * (len(line) + 1), [torso_weights(p) for p in [*line, line[0]]], "metal", sides=6, ends=(False, False), ink=0.0016)
    c, chest = oval(TORSO, 1.258, 0, 0.048), only("Spine2")
    m.loft([([c + Vector((r * sin(t), r * 0.8 * cos(t), z)) for t in around(6)], chest) for z, r in ((0.004, 0.004), (-0.008, 0.015), (-0.052, 0.018), (-0.080, 0.002))], "plum", ends=(True, True), tone=[1.3, 1.15, 0.95, 1.2], ink=0.0024)
    for z in (-0.012, -0.020):
        ring(m, c + Vector((0, 0, z)), 0.0165, 0.0140, 0.0026, chest, "metal", n=14, ink=0.0012)
    m.ball(c + Vector((0, 0, 0.010)), 0.0070, chest, "metal", sides=8, rows=5, ink=0.0014)
    for g in (-1, 1):
        p = oval(TORSO, 1.300, radians(12 * g), 0.044)
        m.ball(p, 0.0090, chest, "white", sides=9, rows=5, ink=0.0016)


@part("extra.garland")
def garland(m):
    """A thick garland of fresh flowers round the neck."""
    whole = [mantle(t, 0.235 + 0.115 * max(cos(t), 0) ** 2, 0.022) for t in around(20)]
    for k, p in enumerate(whole):
        p = p - Vector((0, 0, 0.050 * max(cos(k * pi / 10), 0) ** 2))
        out = Vector((p.x, p.y - 0.046, 0.045)).normalized()
        blend = mantle_weights(p)
        face = facing(out)
        paint = ("rose", "white", "sun", "white")[k % 4]
        for g in (-1, 1):
            leaf(m, p - out * 0.006, out, face @ Vector((g * 0.5, 1 if k % 2 else -1, 0)), 0.044, 0.012, "hemp", blend)
        for q in range(6):
            b = q * pi / 3 + k
            tilt = face @ Matrix.Rotation(b, 3, "Z") @ Matrix.Rotation(radians(-18), 3, "Y")
            m.ball(p + face @ Vector((0.018 * cos(b), 0.018 * sin(b), 0.004)), (0.0150, 0.0105, 0.0044), blend, paint, tilt, sides=7, rows=4, ink=0.0020, tone=0.94 + 0.06 * (q % 2))
        m.ball(p + out * 0.008, (0.0088, 0.0088, 0.0060), blend, "leather" if paint == "sun" else "metal", face, sides=8, rows=4, ink=0.0012)


@part("extra.choker")
def choker(m):
    """A velvet ribbon high on the neck with a gold sun."""
    neck = both("Spine2", "Neck", .5)
    m.loft([([Vector((0, 0.046, 1.462 + dz)) + Vector((r * sin(t), -r * 0.96 * cos(t), 0.004 * cos(t))) for t in around(30)], neck) for dz, r in ((-0.014, 0.068), (-0.012, 0.078), (0.012, 0.076), (0.014, 0.066))], "band", ink=FINE)
    c = Vector((0, -0.036, 1.444))
    for k in range(10):
        a = k * pi / 5
        m.ball(c + Vector((0.020 * sin(a), 0, 0.020 * cos(a))), (0.0050, 0.0040, 0.0105), neck, "metal", Matrix.Rotation(a, 3, "Y"), sides=7, rows=4, ink=0.0016)
    m.ball(c + Vector((0, -0.003, 0)), (0.0145, 0.0070, 0.0145), neck, "metal", sides=12, rows=6, ink=0.0016)
    m.ball(c + Vector((0, -0.009, 0)), (0.0075, 0.0040, 0.0075), neck, "sky", sides=9, rows=5, ink=0.0012)


@part("extra.bangles")
def bangles(m):
    """Bracelets up both wrists: gold, beads and woven thread."""
    for side, _ in SIDES:
        for k, s in enumerate((7.50, 7.72, 7.94, 8.16) if side > 0 else (7.60, 7.90, 8.12)):
            p, r, blend = arm_at(side, s)
            q = arm_at(side, s - 0.4)[0]
            way = facing(p - q) @ Matrix.Rotation(radians(5 * (-1) ** k), 3, "X")
            kind = (k + (side < 0)) % 4
            if kind == 1:
                for j in range(14):
                    t = j * pi / 7
                    m.ball(p + way @ Vector(((r + 0.007) * cos(t), (r + 0.007) * sin(t), 0)), 0.0078, blend, ("sky", "white", "rose")[j % 3], sides=7, rows=4, ink=0.0014)
            else:
                ring(m, p, r + 0.006, r + 0.006, 0.0046, blend, ("metal", "", "accent", "metal")[kind], way, n=22, ink=0.0018, tall=0.0100 if kind == 2 else 0.0050)


@part("extra.coinbelt")
def coinbelt(m):
    """A hip belt of gold links and coins that swings when she walks."""
    slope = lambda a: 0.968 + 0.012 * cos(a + 0.6)
    line = [oval(SKIRT, slope(a), a, 0.024) for a in around(48)]
    m.tube([*line, line[0]], [0.0062] * 49, only("Hips"), "metal", sides=7, ends=(False, False), ink=0.0022)
    for k in range(24):
        a = k * pi / 12
        p = oval(SKIRT, slope(a) - 0.022 - 0.006 * (k % 2), a, 0.032)
        turned_ = Matrix.Rotation(a, 3, "Z")
        m.ball(p, (0.0145, 0.0034, 0.0145), hang(p), "metal", turned_, sides=11, rows=4, ink=0.0018)
        m.ball(oval(SKIRT, slope(a), a, 0.030), 0.0080, only("Hips"), ("sky", "rose")[k % 2], sides=7, rows=4, ink=0.0014)
    for j, x in enumerate((-0.4, 0.0, 0.4)):
        for i in range(4 - abs(j - 1)):
            p = oval(SKIRT, slope(0.5) - 0.048 - 0.030 * i, 0.5 + x * 0.30, 0.034 + 0.012 * i)
            m.ball(p, (0.0125, 0.0034, 0.0125), hang(p), "metal", Matrix.Rotation(0.5, 3, "Z"), sides=10, rows=4, ink=0.0018, tone=0.94 + 0.06 * (i % 2))


@part("extra.fringebag")
def fringebag(m):
    """A little suede bag on the hip, long fringe below and a flower on its flap."""
    hips = only("Hips")
    tilt = Matrix.Rotation(radians(52), 3, "Z") @ Matrix.Rotation(radians(5), 3, "X")
    c = Vector((0.196, -0.128, 0.900))
    place = lambda x, y, z: c + tilt @ Vector((x, y, z))
    rows = ((-0.070, 0.80, 0.50), (-0.062, 0.98, 0.90), (-0.020, 1.05, 1.10), (0.030, 1.0, 1.0), (0.062, 0.92, 0.70), (0.068, 0.80, 0.40))
    m.loft([([place(0.076 * s * bend(cos(a), 3), 0.030 * d * bend(sin(a), 2.6), z) for a in around(28)], hips) for z, s, d in rows], "leather", ends=(True, True), tone=[0.8, 0.95, 1.05, 1.05, 1.0, 0.9])
    # The flap comes over the front to a round edge.
    flap = lambda u, v, g=0.0: place(0.078 * u * (1 - 0.10 * v * v), -0.034 - 0.006 * sin(pi * v) - g, 0.070 - v * (0.086 + 0.030 * (1 - u * u) ** 0.5))
    first = len(m.faces)
    m.loft([([*(flap(i / 8 - 1, v, 0.004) for i in range(17)), *(flap(1 - i / 8, v, -0.006) for i in range(17))], hips) for v in (0.0, 0.2, 0.4, 0.6, 0.8, 1.0)], "leather", ends=(True, True), tone=1.16, ink=FINE)
    front = Cloth(m, first)
    stitches(m, front, [flap(x, 0.90, 0.02) for x in (-0.9, -0.5, 0, 0.5, 0.9)], "lace", 1.0, 0.012, 0.0018)
    daisy(m, front, lambda x, y: place(x, -0.070, y + 0.016), 0.032, "rose", "sun", 6)
    fringe(m, [place(-0.070 + 0.0117 * k, -0.012, -0.066) for k in range(13)], 0.110, hips, "leather", 0.0060, 1.08)
    sling(m, place(-0.070, 0, 0.060), place(0.070, 0, 0.060), -1, "leather", hips, 0.0090, 1.1, None)


@part("extra.shawl")
def shawl(m):
    """A crocheted shawl round the shoulders, pointed behind, striped and fringed."""
    point = lambda a: 0.60 + 0.34 * smooth((-cos(a) - 0.2) / 0.8) - 0.06 * max(cos(a), 0)
    n, rows = 72, 12
    place = lambda a, f, g=0.0: mantle(a, mix(0.10, point(a), f), 0.014 + g + 0.004 * f * sin(10 * a))
    first = len(m.faces)
    m.loft([*[([place(a, i / rows) for a in around(n)], mantle_weights) for i in range(rows + 1)], *[([place(a, f, -0.009) for a in around(n)], mantle_weights) for f in (1.0, 0.5)]], "accent", tone=[lambda p: 0.94 + 0.06 * sin(p.z * 420)] * (rows + 1) + [0.55] * 2)
    for row, paint in {2: "white", 5: "rose", 6: "sun", 9: "white"}.items():
        for k in range(n):
            m.paints[first + row * n + k] = paint
    fringe(m, [place(a, 1.0, -0.003) for a in around(56)], 0.062, mantle_weights, "white", 0.0058)
    knot = mantle(0, 0.34, 0.034)
    blossom_at = Vector((0, -1, 0.25)).normalized()
    chest = only("Spine2")
    face = facing(blossom_at)
    for q in range(7):
        b = q * 2 * pi / 7
        m.ball(knot + face @ Vector((0.022 * cos(b), 0.022 * sin(b), 0.004)), (0.0180, 0.0110, 0.0050), chest, "sun", face @ Matrix.Rotation(b, 3, "Z"), sides=8, rows=4, ink=0.0020)
    m.ball(knot + blossom_at * 0.008, (0.0120, 0.0120, 0.0070), chest, "leather", face, sides=9, rows=5, ink=0.0014)


# --- locs, tams and drums ---------------------------------------------------------------------

def loc(m, path, wide, seed=0):
    """One rope of hair along `path`: round, wound and a little uneven, blunt at its tip."""
    rnd = random.Random(seed)
    n, sides, u0 = len(path) - 1, 7, rnd.random() * 0.6
    verts, faces, uv = [], [], []
    turn_ = rnd.uniform(0, 6)
    for i, p in enumerate(path):
        f = i / n
        along = (path[min(i + 1, n)] - path[max(i - 1, 0)]).normalized()
        out = p - Vector((0, 0.06, min(p.z, 1.72)))
        out = (out - along * out.dot(along)).normalized()
        across = along.cross(out)
        r = wide / 2 * (0.86 + 0.16 * sin(i * 2.4 + turn_)) * mix(0.8, 1.0, smooth(f / 0.3)) * (0.55 if i == n else 1)
        for k in range(sides):
            a = k / sides * 2 * pi + i * 0.35
            verts.append(p + across * (r * cos(a)) + out * (r * sin(a)))
            uv.append((u0 + k / sides * 0.3, mix(0.95, 0.10, f)))
    for i in range(n):
        for k in range(sides):
            a, b = i * sides + k, i * sides + (k + 1) % sides
            faces.append((a, b, b + sides, a + sides))
    faces += [tuple(range(sides)), tuple(range(n * sides, (n + 1) * sides))]
    m.add(verts, faces, fall, "hair", [0.90 + 0.10 * (i // sides % 2) for i in range(len(verts))], 0.0042, uv=uv)


def locs(m, tiers, wide=0.040, seed=1, front=1.735, jag=0.035, ties=0):
    """Locs all round the head; each tier is (how low, how far out, how many)."""
    rnd = random.Random(seed)
    for tier, (low, puff, number) in enumerate(tiers):
        for j in range(number):
            a = 360 * (j + 0.5 * (tier % 2)) / number + rnd.uniform(-3, 3)
            t = degrees(turn(radians(a)))
            z = low + rnd.uniform(-jag, jag)
            if t < 58:
                # Off the face.
                z = max(z, front + 0.030 * rnd.random())
            path = over(a, z, puff, kick=0.010, count=15)
            sway, phase = rnd.uniform(0.004, 0.012), rnd.uniform(0, 6)
            path = [p + Vector((cos(radians(a)), sin(radians(a)), 0)) * (sway * smooth(i / 8) * sin(i * 0.9 + phase)) for i, p in enumerate(path)]
            loc(m, path, wide * rnd.uniform(0.88, 1.12), seed * 100 + tier * 40 + j)
            if ties and t > 58 and tier == len(tiers) - 1 and j % ties == 0:
                # A bead of metal, wood or colour near the end. Only the outer locs have them: under others, just slivers show.
                p, q = path[-4], path[-3]
                way = (q - p).normalized() * 0.036
                m.tube([p + way * f for f in (0, 0.2, 0.8, 1)], [wide * w for w in (0.60, 0.76, 0.76, 0.60)], fall(p), ("metal", "wood", "band", "sun")[j // ties % 4], sides=10, ink=0.0024)


@part("hair.dreads")
def hair_dreads(m):
    """Long locs down the back and over the shoulders."""
    undercap(m)
    # Hair behind the locs, so the clothes do not show between them.
    sheet_of(m, 1.27, 11, 0.004, 0.125, 92, 268, seed=9, point=4)
    locs(m, ((1.22, 0.022, 22), (1.20, 0.040, 22), (1.27, 0.060, 19)), 0.044, 3, ties=3)


@part("hair.locs")
def hair_locs(m):
    """Locs to the jaw, swinging free."""
    undercap(m)
    locs(m, ((1.50, 0.030, 20), (1.55, 0.054, 18), (1.66, 0.066, 11)), 0.040, 5, front=1.720, ties=3)


@part("hair.locsup")
def hair_locsup(m):
    """Locs gathered high and tied, the ends spilling over."""
    knot = scalp((0, 0.40, 0.9), 0.030)
    undercap(m)
    middle = Vector((0, 0.07, 1.70))
    for j in range(26):
        a = radians(j * 360 / 26)
        t = degrees(turn(a))
        rim = skin_at(a, mix(1.800, 1.575, smooth((t - 60) / 40)), 0.014)
        path = []
        for i in range(11):
            f = i / 10
            d = (rim - middle).normalized().slerp((knot - middle).normalized(), f)
            path.append(rim if i == 0 else scalp(d, mix(0.016, 0.030, f)))
        loc(m, path, 0.040, 700 + j)
    band(m, knot, (0, 0.4, 0.9), 0.046)
    for j in range(17):
        a = radians(j * 360 / 17 + 8)
        way = Vector((sin(a), -cos(a) * 0.9 + 0.25, 0))
        reach = 0.135 + 0.040 * (j % 3) / 2
        drop = mix(0.10, 0.26, smooth((way.y + 0.2) / 1.0)) + 0.02 * (j % 2)
        path = curve([knot, knot + Vector((0, 0.02, 0.060)) + way * reach * 0.35, knot + way * reach + Vector((0, 0.01, 0.050)),
                      knot + way * (reach * 1.45) + Vector((0, 0.01, -drop * 0.35)), knot + way * (reach * 1.55) + Vector((0, 0.01, -drop))], 12)
        loc(m, path, 0.040, 760 + j)


@part("hat.tam")
def tam(m):
    """A big crocheted tam in rounds of red, gold and green, full at the back with the hair tucked in it."""
    n, rings = 72, 26
    first = len(m.faces)
    full = lambda a, f: 0.115 * sin(pi * min(f * 0.92 + 0.02, 1)) ** 0.8 * (0.55 + 0.45 * smooth((0.9 - cos(a)) / 1.6))
    line, cloth = crown(m, "hat", 26, 14, -8, 0.044, 0.020, n=n, rings=rings, shape=lambda a, f: 0.0030 * cos(a * 24 + f * 60) * (1 - f * f) + full(a, f),
                        tone=lambda p: 0.95 + 0.06 * cos(atan2(p.x, 0.066 - p.y) * 24))
    rounds = ("hat", "hat", "hat", "band", "band", "sun", "sun", "hat", "hat", "pupil")
    for row in range(rings):
        for k in range(n):
            m.paints[first + row * n + k] = rounds[row % len(rounds)]
    rib = []
    for low, grow in ((-0.024, 0.000), (-0.028, 0.012), (-0.010, 0.020), (0.012, 0.020), (0.026, 0.012), (0.028, 0.000)):
        rib.append(([hair_at(degrees(a), line(a), 0.040 + grow + 0.0028 * cos(k * pi) * (grow > 0.01)) + Vector((0, 0, low)) for k, a in enumerate(around(96))], H))
    m.loft(rib, "pupil", tone=[0.6, 1.0, 1.3, 1.3, 1.0, 0.6])


@part("hat.crownwrap")
def crownwrap(m):
    """A tall cloth wrap over the hair, wound in broad folds."""
    n, first = 80, len(m.faces)
    fold = lambda a, f: 0.011 * abs(sin(f * 4.5 * pi + a * 0.9)) + 0.050 * sin(pi * min(f, 1)) ** 0.7
    line, cloth = crown(m, "hat", 30, 14, -4, 0.036, 0.085, n=n, rings=22, shape=fold,
                        tone=lambda p: 1.0)
    for row in range(22):
        for k in range(n):
            m.paints[first + row * n + k] = {3: "sun", 8: "band", 9: "band", 14: "sun"}.get(row, "hat")
    binding(m, [hair_at(degrees(a), line(a), 0.044) for a in around(n)], "sun", 0.0090, weights=lambda p: H, closed=True)


@part("top.rootstee")
def rootstee(m):
    """A tee with red, gold and green across the chest."""
    first = len(m.faces)
    bodice(m, "top", 4, 0.018, grow=0.016, low=1.005, puff=0.012, flare=0.020)
    trunk = lambda p: abs(p.x) < mix(0.176, 0.128, smooth((p.z - 1.24) / 0.15))
    rows = ((1.268, 1.300, "band"), (1.236, 1.268, "sun"), (1.204, 1.236, "accent"))
    for z in (1.204, 1.236, 1.268, 1.300):
        m.cut(first, (0, 0, z), (0, 0, 1), trunk)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        for low, high, paint in rows:
            if trunk(c) and low < c.z < high:
                m.paints[n] = paint
    cloth = Cloth(m, first)
    armhole_seam(m, cloth, "top")
    for side, _ in SIDES:
        cuff(m, side, 4, 0.028, 0.012, "trim", 0.008)
    neckline(m, "trim")


@part("top.dashiki")
def dashiki(m):
    """A loose tunic to the hip, its neck and hem worked in red, gold and green."""
    cloth = bodice(m, "top", 5, 0.030, grow=0.028, low=1.000, faces=2200, over=True, flare=0.026)
    armhole_seam(m, cloth, "top")
    for side, _ in SIDES:
        cuff(m, side, 5, 0.044, 0.020, "band", 0.009)
    tail = lambda z, a, g=0.0: pleat(z, a, 0.044 + 0.10 * max(1.03 - z, 0) + g, 5)
    heights = (1.050, 1.010, 0.960, 0.905, 0.850, 0.815)
    m.loft([*[([tail(z, a) for a in around(70)], hang) for z in heights], *[([tail(z, a, -0.012) for a in around(70)], hang) for z in reversed(heights[2:])]], "top",
           tone=[pleat_tone(5)] * 6 + [0.5] * 4)
    for z, paint in ((0.822, "band"), (0.840, "sun"), (0.858, "accent")):
        binding(m, [tail(z, a, 0.002) for a in around(70)], paint, 0.0085, weights=hang, closed=True)
    first = len(m.faces)
    rows = [([mantle(a, f, 0.014) for a in around(56)], mantle_weights) for f in (0.02, 0.09, 0.16, 0.23)]
    m.loft(rows, "band", ink=FINE)
    for k, paint in enumerate(("band", "sun", "accent")):
        for j in range(56):
            m.paints[first + k * 56 + j] = paint
    whole = Cloth(m, 0)
    # The panel down the chest.
    for g, paint in ((0, "sun"), (-1, "accent"), (1, "accent")):
        banding(m, whole, [oval(TORSO, z, radians(g * 9), 0.07) for z in (1.345, 1.280, 1.210, 1.140)], 0.0125, paint, 1.0, 0.0050, 12)
    for z in (1.325, 1.270, 1.215, 1.160):
        p, out, blend = whole.on(oval(TORSO, z, 0, 0.09), 0.006)
        m.ball(p, (0.0095, 0.0095, 0.0045), blend, "band", facing(out), sides=9, rows=4, ink=0.0016)


@part("top.trackjacket")
def trackjacket(m):
    """A zipped track jacket with three bright lines down each sleeve."""
    cloth = bodice(m, "top", 9, 0.022, grow=0.024, low=0.985, faces=2500, over=True)
    rumple(m, cloth, "top", 9)
    armhole_seam(m, cloth, "top")
    for side, _ in SIDES:
        cuff(m, side, 9, 0.030, 0.016, "trim", 0.008)
        for turn_, paint in ((66, "band"), (90, "sun"), (114, "accent")):
            banding(m, cloth, [on_arm(side, s, turn_) for s in (1.6, 2.4, 3.4, 4.4, 5.4, 6.6, 7.7)], 0.0075, paint, 1.0, 0.0040, 24)
    neckline(m, "trim", 0.026, 0.012)
    banding(m, cloth, [oval(TORSO, z, 0, 0.09) for z in (1.400, 1.300, 1.200, 1.100, 1.010)], 0.0060, "trim", 1.0, 0.0045, 18)
    p, out, blend = cloth.on(oval(TORSO, 1.375, 0, 0.09), 0.009)
    m.box(p, (0.0065, 0.0130, 0.0030), blend, "metal", facing(out), ink=0.0018)
    m.loft([([oval(TORSO, 0.995 + dz, a, 0.030 + g) for a in around(40)], torso_weights) for dz, g in ((-0.018, -0.004), (-0.016, 0.014), (0.012, 0.014), (0.014, -0.004))], "trim", ink=0.0022)


@part("extra.drum")
def drum(m):
    """A hand drum at the left hip on a straight strap, roped and painted."""
    hips = only("Hips")
    tilt = Matrix.Rotation(radians(36), 3, "Z") @ Matrix.Rotation(radians(14), 3, "X")
    c = Vector((0.186, -0.236, 0.850))
    start, size = len(m.verts), 1.6
    place = lambda x, y, z: c + tilt @ Vector((x, y, z))
    ring_ = lambda r, z, n=32: [place(r * cos(a), r * sin(a), z) for a in around(n)]
    first = len(m.faces)
    shape = ((-0.150, 0.066), (-0.144, 0.070), (-0.100, 0.062), (-0.050, 0.064), (-0.018, 0.072), (0.014, 0.082), (0.046, 0.092), (0.100, 0.100), (0.112, 0.100))
    m.loft([(ring_(r, z), hips) for z, r in shape], "wood", ends=(True, True), tone=0.95)
    for row, paint in {3: "accent", 4: "sun", 5: "band"}.items():
        for k in range(32):
            m.paints[first + row * 32 + k] = paint
    # The skin, its hoop, and the rope that tightens it.
    m.loft([(ring_(0.101, 0.106), hips), (ring_(0.101, 0.117), hips), (ring_(0.090, 0.121), hips)], "lace", ends=(False, True), tone=1.12)
    for z, r in ((0.098, 0.106), (-0.096, 0.067)):
        hoop = ring_(r, z, 24)
        m.tube([*hoop, hoop[0]], [0.0052] * 25, hips, "pupil", sides=6, ends=(False, False), ink=0.0018, tone=1.4)
    zig = [place(r * cos(a), r * sin(a), z) for k in range(20) for a, (z, r) in ((k * pi / 10, ((0.094, 0.107), (-0.092, 0.069))[k % 2]),)]
    for a, b in zip(zig, zig[1:] + zig[:1]):
        m.tube([a, (a + b) / 2 + ((a + b) / 2 - c).normalized() * 0.010, b], [0.0028] * 3, hips, "white", sides=5, ink=0.0012)
    bigger(m, start, c, size)
    sling(m, c + tilt @ Vector((-0.100, 0, 0.094)) * size, c + tilt @ Vector((0.100, 0, 0.094)) * size, -1, "band", hips, 0.0160)


# --- hippie boots -----------------------------------------------------------------------------

def tops(m, side, z, r, paint, tone=1.0, thick=0.0075, tall=0.010):
    """The bound edge of a boot leg."""
    ring(m, down_leg(side, z) + Vector((side * 0.004, 0, 0)), r, r, thick, leg_weights(*leg(side)), paint, n=26, tall=tall, tone=tone)


def on_shaft(side, a, z):
    """Coordinates for a print on a boot leg."""
    return lambda x, y: on_leg(side, z + y, side * a + degrees(x / 0.075) , 0.15)


def raised(m, side, middle, across, weigh, sole, high, paint):
    """A tall block heel under the back of a shoe."""
    back = [middle(f) + across * ((w + 0.004) * g) for g, run in ((1, LAST[:4]), (-1, LAST[3::-1])) for f, w, _ in run]
    mid = sum(back, Vector()) / len(back)
    name = "Left" if side > 0 else "Right"
    m.loft([([mid + (p - mid) * s + Vector((0, 0, z)) for p in back], only(name + "Foot")) for z, s in ((0.001, 1.02), (0.006, 1.04), (high * 0.6, 0.94), (high, 1.0))], paint, ends=(True, True), tone=0.9, ink=0.0026)


def shine(m, on, side, high, paint="shoes"):
    for a, w in ((-34, 0.0075), (-18, 0.0038)):
        crease(m, on, [on_leg(side, high * f, a, 0.15) for f in (0.94, 0.78, 0.62)], w, paint, 1.7, 0.0014)


@part("shoes.gogo")
def gogo(m):
    """Shining boots to the knee on a block heel, zipped up the side."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.034, 1.0, heel_=0, rand="shoes", thread=None)
        raised(m, side, middle, across, weigh, 0.034, 0.032, "shoes")
        hide, shin = shaft(m, side, out, [(0.075, .055), (0.130, .057), (0.200, .061), (0.290, .070), (0.380, .075), (0.440, .077)], faces=620, slack=0.0010)
        tops(m, side, 0.442, 0.074, "band")
        shine(m, hide, side, 0.420)
        crease(m, skin, [over_foot(middle, across, f, a) for f, a in ((0.74, 122), (0.84, 114), (0.92, 96))], 0.0085, "shoes", 1.7, 0.0014)
        o = 1 if across.x * side > 0 else -1
        zip_ = [down_leg(side, z) - across * (o * 0.13) for z in (0.110, 0.22, 0.33, 0.430)]
        crease(m, hide, zip_, 0.0038, "metal", 1.0, 0.0022, 14, 1.0)
        daisy(m, hide, lambda x, y: down_leg(side, 0.380 + y) + across * (o * 0.12) + out * (0.02 + x), 0.030, "rose", "sun", 6)


@part("shoes.fringeboots")
def fringeboots(m):
    """Suede to the calf in three tiers of fringe, laced with beads."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.026, 1.0, heel_=0.012, rand="leather", thread=1.6)
        hide, shin = shaft(m, side, out, [(0.075, .056), (0.130, .060), (0.200, .066), (0.290, .073), (0.390, .078)], faces=560)
        for z, r, long in ((0.385, 0.080, 0.085), (0.290, 0.076, 0.080), (0.200, 0.069, 0.070)):
            tops(m, side, z, r - 0.003, "shoes", 1.12, 0.0070, 0.011)
            fringe(m, [down_leg(side, z - 0.004) + Vector((side * 0.004 + (r + 0.004) * cos(t), (r + 0.004) * sin(t), 0)) for t in around(24)], long, lambda p: shin(p), "shoes", 0.0072)
            for k in range(3):
                p = down_leg(side, z) + out * (r + 0.006) + across * (0.020 * (k - 1))
                m.ball(p, 0.0075, shin, ("sky", "white", "sky")[k], sides=8, rows=5, ink=0.0014)
        crease(m, skin, [over_foot(middle, across, f, b) for f, b in ((0.50, 34), (0.70, 44), (0.86, 66), (0.89, 90), (0.86, 114), (0.70, 136), (0.50, 146))], 0.0032, "shoes", 0.60, 0.0018, 18, 1.0)


@part("shoes.moccasins")
def moccasins(m):
    """Soft ankle boots, gathered over the toe, beaded and tied with a thong."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.018, 1.02, heel_=0, rand="shoes", thread=None)
        hide, shin = shaft(m, side, out, [(0.070, .058), (0.120, .062), (0.170, .066), (0.215, .070)], faces=460)
        cuff_ = ((0.012, -0.012), (0.014, 0.002), (0.008, 0.010), (-0.046, 0.020), (-0.050, 0.014), (-0.044, 0.002))
        first = len(m.faces)
        m.loft([([down_leg(side, 0.214 + dz) + Vector((side * 0.003 + (0.070 + g) * cos(a), (0.070 + g) * sin(a), 0)) for a in around(26)], shin) for dz, g in cuff_], "shoes", tone=[0.5, 1.12, 1.14, 1.08, 0.8, 0.5], ink=FINE)
        turned_ = Cloth(m, first)
        for k in range(9):
            a = k * 40 - 160
            place = lambda x, y: on_leg(side, 0.196 + y, a + degrees(x / 0.085), 0.12)
            decal(m, turned_, place, [(0, 0.014), (0.012, 0), (0, -0.014), (-0.012, 0)], ("rose", "sky", "white")[k % 3])
        fringe(m, [down_leg(side, 0.168) + Vector((side * 0.003 + 0.086 * cos(t), 0.086 * sin(t), 0)) for t in around(22)], 0.046, lambda p: shin(p), "shoes", 0.0060)
        # The apron, puckered all round.
        rim = [(0.46, 30), (0.66, 40), (0.82, 60), (0.88, 90), (0.82, 120), (0.66, 140), (0.46, 150)]
        crease(m, skin, [over_foot(middle, across, f, b) for f, b in rim], 0.0060, "shoes", 0.66, 0.0024, 22, 1.0)
        stitches(m, skin, [over_foot(middle, across, f + 0.02, b) for f, b in rim], "lace", 1.0, 0.018, 0.0030, 0.0040)
        daisy(m, skin, lambda x, y: over_foot(middle, across, 0.78 - y / 0.30, 90 - degrees(x / 0.10)), 0.028, "sun", "rose", 8)


@part("shoes.platforms")
def platforms(m):
    """Seventies platform boots, striped through the sole, a star on the leg."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.050, 0.98, heel_=0, rand="band", thread=None)
        for z, paint in ((0.018, "sun"), (0.030, "rose")):
            rim = [middle(f) + across * ((w + 0.0095) * g) + Vector((0, 0, z)) for g, run in ((1, LAST), (-1, LAST[::-1])) for f, w, _ in run]
            m.tube([*rim, rim[0]], [(0.0040, 0.0062)] * (len(rim) + 1), weigh, paint, sides=6, ends=(False, False), ink=0.0012, across=(0, 0, 1))
        hide, shin = shaft(m, side, out, [(0.085, .055), (0.140, .058), (0.210, .063), (0.290, .070), (0.370, .076)], faces=560, slack=0.0014)
        tops(m, side, 0.372, 0.074, "band")
        shine(m, hide, side, 0.350)
        o = 1 if across.x * side > 0 else -1
        star(m, hide, lambda x, y: down_leg(side, 0.275 + y) + across * (o * 0.13) + out * x, 0.046, "sun")
        star(m, hide, lambda x, y: down_leg(side, 0.275 + y) + across * (o * 0.13) + out * x, 0.026, "rose", lift=0.0040)
        crease(m, skin, [over_foot(middle, across, 0.76, a) for a in (8, 50, 90, 130, 172)], 0.0060, "sun", 1.0, 0.0024, 12, 1.0)
        crease(m, skin, [over_foot(middle, across, 0.71, a) for a in (8, 50, 90, 130, 172)], 0.0060, "rose", 1.0, 0.0024, 12, 1.0)
        crease(m, skin, [over_foot(middle, across, f, a) for f, a in ((0.82, 118), (0.88, 108), (0.93, 92))], 0.0070, "shoes", 1.7, 0.0014)


@part("shoes.grannyboots")
def grannyboots(m):
    """High laced boots on a curved heel, with a scalloped edge."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.032, 0.94, heel_=0, rand="leather", thread=None)
        raised(m, side, middle, across, weigh, 0.032, 0.030, "leather")
        hide, shin = shaft(m, side, out, [(0.075, .053), (0.130, .055), (0.200, .059), (0.280, .066), (0.330, .070)], faces=560, slack=0.0014)
        wavy = lambda a: 0.008 * abs(cos(5 * (a - atan2(out.y, out.x))))
        m.loft([([down_leg(side, 0.330 + dz) + Vector((side * 0.004 + (0.070 + g) * cos(a), (0.070 + g) * sin(a), wavy(a) * (dz > 0))) for a in around(60)], shin) for dz, g in ((-0.016, 0.000), (-0.014, 0.005), (0.006, 0.005), (0.008, 0.000), (-0.01, -0.010))], "band", tone=[0.9, 1, 1.05, 0.8, 0.5], ink=FINE)
        rows = []
        for z in (0.135, 0.165, 0.195, 0.225, 0.255, 0.285):
            pair = [hide.on(down_leg(side, z) + out * 0.14 + across * (g * 0.040), 0.004) for g in (-1, 1)]
            rows.append(pair)
            for p, o, _ in pair:
                m.ball(p, (0.0054, 0.0054, 0.003), shin, "metal", facing(o), sides=7, rows=4, ink=0.0012)
        for low, high in zip(rows, rows[1:]):
            for g in (0, 1):
                a, b = low[g][0], high[1 - g][0]
                m.tube([a, hide.on((a + b) / 2 + out * 0.05, 0.006 + 0.002 * g)[0], b], [0.0040] * 3, shin, "white", sides=6, ink=0.0014)
        tie_bow(m, (rows[-1][0][0] + rows[-1][1][0]) / 2 + out * 0.010, across, Vector((0, 0, -1)), shin, "white", 0.0044, 1.2)
        crease(m, skin, [over_foot(middle, across, 0.75, a) for a in (10, 50, 90, 130, 170)], 0.0044, "band", 1.0, 0.0022, 16, 1.0)
        crease(m, skin, [over_foot(middle, across, 0.82, 120), over_foot(middle, across, 0.88, 106), over_foot(middle, across, 0.92, 86)], 0.0060, "shoes", 1.5, 0.0014)


@part("shoes.chelsea")
def chelsea(m):
    """Suede ankle boots with elastic sides, a peace sign stitched at the heel."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.030, 1.0, heel_=0.020, thread=1.5)
        hide, shin = shaft(m, side, out, [(0.075, .056), (0.120, .058), (0.170, .060), (0.215, .064)], faces=440, slack=0.0018)
        tops(m, side, 0.216, 0.061, "shoes", 0.9)
        for g in (-1, 1):
            patch(m, hide, lambda u, v: down_leg(side, 0.156 + 0.046 * v) + across * (g * 0.12) + out * (0.026 * u * (1 + 0.4 * v)), "band", 1.0, 0.0034, 4, 5, 0.0016)
            for u in (-0.014, 0, 0.014):
                crease(m, hide, [down_leg(side, z) + across * (g * 0.12) + out * u for z in (0.122, 0.156, 0.190)], 0.0020, "band", 0.62, 0.0058, 4, 1.0)
        for d in (1, -1):
            ring_ = [down_leg(side, 0.226) + out * (d * 0.064) + across * (0.012 * cos(t)) + Vector((0, 0, 0.020 * sin(t))) for t in around(12)]
            m.tube([*ring_, ring_[0]], [0.0038] * 13, shin, "band", sides=6, ends=(False, False), ink=0.0016)
        daisy(m, skin, lambda x, y: over_foot(middle, across, 0.82 - y / 0.30, 90 - degrees(x / 0.10)), 0.034, "white", "sun", 8)
        crease(m, skin, [over_foot(middle, across, 0.80, 124), over_foot(middle, across, 0.88, 112), over_foot(middle, across, 0.92, 96)], 0.0060, "shoes", 1.4, 0.0014)


@part("shoes.daisyboots")
def daisyboots(m):
    """Rubber boots for muddy festivals, covered in daisies."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.036, 1.10, heel_=0.016, thread=None)
        rubber, shin = shaft(m, side, out, [(0.075, .060), (0.130, .068), (0.200, .071), (0.280, .076), (0.360, .083), (0.395, .087)], faces=640, slack=0.0030)
        tops(m, side, 0.396, 0.085, "band", 1.0, 0.009, 0.016)
        for k, (a, z, s) in enumerate(((10, 0.330, 0.036), (-46, 0.265, 0.030), (52, 0.255, 0.034), (104, 0.335, 0.032), (150, 0.250, 0.034), (-100, 0.335, 0.034), (-150, 0.260, 0.030), (4, 0.205, 0.026), (92, 0.180, 0.026), (196, 0.345, 0.030))):
            daisy(m, rubber, on_shaft(side, a, z), s, "white", "sun", 8, k)
        daisy(m, skin, lambda x, y: over_foot(middle, across, 0.78 - y / 0.30, 90 - degrees(x / 0.11)), 0.034, "white", "sun", 8)
        crease(m, skin, [over_foot(middle, across, 0.86, a) for a in (8, 50, 90, 130, 172)], 0.0060, "band", 1.0, 0.0024, 12, 1.0)


@part("shoes.patchboots")
def patchboots(m):
    """Boots pieced from coloured suede, whip-stitched together."""
    scraps = ("shoes", "rose", "sun", "accent", "sky", "band")
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.032, 1.02, heel_=0.020, thread=1.6)
        first = len(m.faces)
        hide, shin = shaft(m, side, out, [(0.075, .056), (0.130, .061), (0.200, .066), (0.290, .073), (0.390, .079)], faces=700, slack=0.0014)
        c = down_leg(side, 0.24)
        for z in (0.165, 0.240, 0.315):
            m.cut(first, (0, 0, z), (0, 0, 1), lambda p: True)
        for k in range(3):
            t = k * pi / 3 + 0.3
            m.cut(first, (c.x, c.y, 0.2), (cos(t), sin(t), 0), lambda p: True)
        for n in range(first, len(m.faces)):
            p = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
            row = sum(p.z > z for z in (0.165, 0.240, 0.315))
            col = int(((atan2(p.y - c.y, p.x - c.x) + pi / 2 - 0.3) % (2 * pi)) / (pi / 3))
            m.paints[n] = scraps[(col * 2 + row * 3 + col // 3) % 6]
        hide = Cloth(m, first)
        for z in (0.165, 0.240, 0.315):
            for q in range(18):
                a = q * 20
                crease(m, hide, [on_leg(side, z - 0.008, a - 2, 0.14), on_leg(side, z + 0.008, a + 2, 0.14)], 0.0024, "white", 1.0, 0.0024, 2, 1.0)
        tops(m, side, 0.390, 0.077, "leather")
        patch(m, skin, lambda u, v: over_foot(middle, across, 0.80 + 0.11 * v, 90 + 34 * u), "sun", 1.0, 0.0034, 6, 5, 0.0018)
        decal(m, skin, lambda x, y: over_foot(middle, across, 0.80 - y / 0.30, 90 - degrees(x / 0.10)), heart_shape(0.026), "rose", lift=0.0062)


@part("shoes.slouchboots")
def slouchboots(m):
    """Soft suede fallen in rings about the ankle, a scarf tied round."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.030, 1.0, heel_=0.022, thread=1.5)
        shin = leg_weights(*leg(side))
        rows = 22
        first = len(m.faces)
        # Each fold rolls over the one below.
        size = lambda f: mix(0.060, 0.079, f) + 0.0085 * abs(sin(f * 4.5 * pi)) ** 0.7
        m.loft([([down_leg(side, mix(0.075, 0.335, f)) + out * (0.010 * (1 - f)) + Vector((side * 0.004 + size(f) * cos(a), size(f) * sin(a), 0.009 * sin(a + 5 * f) * sin(pi * f))) for a in around(26)], shin) for f in (i / rows for i in range(rows + 1))], "shoes", ends=(True, True), tone=[0.72 + 0.32 * abs(sin(i / rows * 4.5 * pi)) ** 0.7 for i in range(rows + 1)])
        tops(m, side, 0.336, 0.078, "shoes", 1.08, 0.0085)
        tops(m, side, 0.300, 0.086, "band", 1.0, 0.0075, 0.015)
        o = 1 if across.x * side > 0 else -1
        knot = down_leg(side, 0.300) + across * (o * 0.096)
        m.ball(knot, (0.016, 0.016, 0.017), shin, "band", ink=FINE)
        for d, long in ((0.022, 0.090), (-0.018, 0.072)):
            end = curve([knot, knot + across * (o * 0.016) + out * d - Vector((0, 0, long * 0.45)), knot + across * (o * 0.014) + out * (d * 1.5) - Vector((0, 0, long))], 5)
            m.tube(end, [(w, 0.004) for w in (0.008, 0.013, 0.016, 0.018, 0.017, 0.010)], shin, "band", sides=8, ink=FINE, across=out)


@part("shoes.combats")
def combats(m):
    """Army boots, disarmed: painted with flowers and laced in yellow."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.044, 1.06, heel_=0.010, thread=1.6)
        hide, shin = shaft(m, side, out, [(0.080, .058), (0.130, .061), (0.190, .064), (0.260, .069), (0.310, .073)], faces=560, slack=0.0020)
        tops(m, side, 0.312, 0.071, "shoes", 0.8, 0.0085, 0.013)
        rows = []
        for z in (0.150, 0.185, 0.220, 0.255, 0.288):
            pair = [hide.on(down_leg(side, z) + out * 0.14 + across * (g * 0.044), 0.004) for g in (-1, 1)]
            rows.append(pair)
            for p, o, _ in pair:
                m.ball(p, (0.0060, 0.0060, 0.003), shin, "metal", facing(o), sides=7, rows=4, ink=0.0012)
        for low, high in zip(rows, rows[1:]):
            for g in (0, 1):
                a, b = low[g][0], high[1 - g][0]
                m.tube([a, hide.on((a + b) / 2 + out * 0.05, 0.006 + 0.002 * g)[0], b], [0.0050] * 3, shin, "sun", sides=6, ink=0.0016)
        laces(m, skin, middle, across, weigh, ((0.44, 24), (0.53, 25), (0.61, 24)), "sun", False, 0.0050)
        tie_bow(m, (rows[-1][0][0] + rows[-1][1][0]) / 2 + out * 0.012, across, Vector((0, 0, -1)), shin, "sun", 0.0052, 1.3)
        for k, (a, z, s, paint) in enumerate(((78, 0.240, 0.036, "rose"), (112, 0.180, 0.026, "white"), (128, 0.270, 0.026, "sky"), (-80, 0.235, 0.034, "sky"), (-116, 0.180, 0.026, "rose"), (180, 0.240, 0.032, "white"))):
            daisy(m, hide, on_shaft(side, a, z), s, paint, "sun", 6, k)
            for g in (-1, 1):
                decal(m, hide, on_shaft(side, a, z), [(g * s * 0.75, -s * 0.5), (g * s * 1.35, -s * 0.4), (g * s * 1.5, -s * 0.85), (g * s, -s * 0.95)], "hemp")
        daisy(m, skin, lambda x, y: over_foot(middle, across, 0.86 - y / 0.30, 90 - degrees(x / 0.10)), 0.034, "rose", "sun", 6)


# --- winter and Christmas ---------------------------------------------------------------------

def fluff(m, path, thick, weights, paint="white", closed=False, tufts=1.0, ink=INK):
    """A roll of fleece along `path`: a soft tube, with tufts standing out all round it."""
    path = [Vector(p) for p in path]
    line = [*path, path[0]] if closed else path
    m.tube(line, [thick * 0.86] * len(line), weights, paint, sides=10, ends=(not closed, not closed), tone=0.88, ink=ink)
    far = [0.0]
    for a, b in zip(line, line[1:]):
        far.append(far[-1] + (b - a).length)
    number = max(round(far[-1] / (thick * 0.52) * tufts), 3)
    for i in range(number):
        d = (i + 0.5) * far[-1] / number
        k = next(j for j in range(len(line) - 1) if far[j + 1] >= d)
        p, way = line[k].lerp(line[k + 1], (d - far[k]) / max(far[k + 1] - far[k], 1e-6)), (line[k + 1] - line[k]).normalized()
        u = way.orthogonal().normalized()
        t = i * 2.39996
        out = u * cos(t) + way.cross(u) * sin(t)
        m.ball(p + out * thick * 0.50, thick * (0.60 + 0.07 * (i % 3)), weights(p) if callable(weights) else weights, paint, sides=8, rows=5, ink=0.0024, tone=0.95 + 0.05 * (i % 2))


def snowflake(m, on, place, s, paint="white", spin=0.0, lift=0.0030):
    """Six arms, each with a pair of barbs. `place(x, y)` is in metres from the middle."""
    for k in range(6):
        a = spin + k * pi / 3
        ray = lambda f, o=0.0: place(s * (f * sin(a) + o * cos(a)), s * (f * cos(a) - o * sin(a)))
        crease(m, on, [ray(0), ray(0.5), ray(1)], s * 0.075, paint, 1.0, lift, 4, 0.8)
        for g in (-1, 1):
            crease(m, on, [ray(0.52), ray(0.66, g * 0.15), ray(0.80, g * 0.30)], s * 0.060, paint, 1.0, lift, 3, 0.8)


def over_head(t, lift, y=-0.02):
    """A point of a band worn from ear to ear: `t` in degrees, 0 on top."""
    return SKULL + Vector((sin(radians(t)) * (SPAN.x + lift), y, cos(radians(t)) * (SPAN.z + lift)))


@part("hat.santa")
def santa(m):
    """A felt cap that flops to the left, with a fleece band and a pompom at its tip."""
    line = lambda a: mix(26, -8, smooth(turn(a) / pi))
    base = [hair_at(degrees(a), line(a), 0.058) for a in around(52)]
    low = sum(base, Vector()) / 52
    spine = curve([low, low + Vector((0.002, 0.004, 0.110)), low + Vector((0.020, 0.010, 0.215)), low + Vector((0.100, 0.020, 0.300)), low + Vector((0.225, 0.030, 0.295)), low + Vector((0.335, 0.036, 0.205)), low + Vector((0.378, 0.040, 0.070)), low + Vector((0.382, 0.040, -0.030))], 26)
    sizes = [(0, 1.0), (0.16, 1.0), (0.30, 0.82), (0.45, 0.55), (0.62, 0.36), (0.82, 0.22), (1.0, 0.13)]
    rings = []
    for i, c in enumerate(spine):
        f = i / 26
        k = next(k for k in range(6) if f <= sizes[k + 1][0])
        size = mix(sizes[k][1], sizes[k + 1][1], (f - sizes[k][0]) / (sizes[k + 1][0] - sizes[k][0]))
        size *= 1 + 0.035 * sin(f * 30) * smooth((f - 0.25) / 0.2)
        along = (spine[min(i + 1, 26)] - spine[max(i - 1, 0)]).normalized()
        lean = facing(along) if i > 1 else Matrix.Identity(3)
        flat = smooth(f / 0.3)
        rings.append(([c + lean @ (Vector((p.x - low.x, p.y - low.y, (p.z - low.z) * (1 - flat))) * size) for p in base], H))
    first = len(m.faces)
    m.loft(rings, "hat", ends=(False, True))
    felt = Cloth(m, first)
    for a, z, w in ((-30, 0.110, 0.009), (28, 0.140, 0.008), (140, 0.120, 0.009), (-110, 0.100, 0.008)):
        crease(m, felt, [low + Vector((0.3 * sin(radians(a + b)), -0.3 * cos(radians(a + b)), z + d)) for b, d in ((-22, -0.020), (0, 0.004), (24, 0.034))], w, "hat", 0.72)
    fluff(m, [hair_at(degrees(a), line(a), 0.068) for a in around(48)], 0.040, H, "band", closed=True)
    tip = spine[-1] + Vector((0.004, 0, -0.030))
    m.ball(tip, 0.044, H, "band", sides=12, rows=8, tone=0.86)
    for i in range(30):
        z = 1 - 2 * (i + 0.5) / 30
        a = i * 2.39996
        out = Vector((cos(a) * (1 - z * z) ** 0.5, sin(a) * (1 - z * z) ** 0.5, z))
        m.ball(tip + out * 0.036, 0.0185, H, "band", sides=7, rows=5, ink=0.0024, tone=0.95 + 0.05 * (i % 2))


@part("hat.antlers")
def antlers(m):
    """Felt antlers and two ears on a band, with holly at the foot; they go with any hair."""
    band = [over_head(t, 0.070) for t in range(-84, 85, 7)]
    m.tube(band, [(0.013, 0.006)] * len(band), H, "band", sides=8, ink=FINE, across=(0, 1, 0))
    for side, _ in SIDES:
        foot = over_head(side * 24, 0.066)
        p = lambda x, z, y=0.0: foot + Vector((side * x, y, z))
        beam = curve([p(0, -0.010), p(0.022, 0.060), p(0.062, 0.118, 0.006), p(0.080, 0.185, 0.004), p(0.070, 0.245, -0.006)], 14)
        m.tube(beam, [mix(0.0200, 0.0120, i / 14) for i in range(14)] + [0.006], H, "hat", sides=10, tone=lambda q: 0.86 + 0.14 * smooth((q.z - foot.z) / 0.10))
        for root, end in ((5, (0.004, 0.128)), (8, (0.132, 0.178)), (11, (0.032, 0.232))):
            q = beam[root]
            tip = p(end[0], end[1], -0.004)
            m.tube(curve([q, q.lerp(tip, 0.55) + Vector((0, 0, -0.008)), tip], 6), [0.0135, 0.0130, 0.0125, 0.0120, 0.0110, 0.0095, 0.0050], H, "hat", sides=9)
        # A leaf-shaped ear, pale inside.
        root = over_head(side * 47, 0.066)
        out = Vector((side * 0.88, 0, 0.36)).normalized()
        ear = [root + out * d for d in (-0.008, 0.020, 0.052, 0.080, 0.104)]
        m.tube(ear, [(w, 0.010) for w in (0.012, 0.027, 0.032, 0.022, 0.004)], H, "hat", sides=12, across=(-out.z, 0, out.x * 1.0))
        m.tube([q + Vector((0, -0.0085, 0)) for q in ear[1:]], [(w, 0.004) for w in (0.013, 0.019, 0.013, 0.003)], H, "accent", sides=10, ink=0, across=(-out.z, 0, out.x))
        for k, turn_ in enumerate((-1, 1)):
            leaf(m, foot + Vector((0, -0.022, 0.004)), Vector((0, -1, 0.35)), Vector((turn_, 0, 0.35)), 0.046, 0.015, "hemp", H, 0.92 + 0.08 * k)
        for x, z in ((-0.009, 0.0), (0.009, 0.002), (0.0, 0.014)):
            m.ball(foot + Vector((x, -0.030, z)), 0.0098, H, "band", sides=9, rows=6, ink=0.0020)


@part("hat.earmuffs")
def earmuffs(m):
    """Two fat pads of fleece on a band; they go with any hair."""
    band = [over_head(t, 0.066, 0.0) for t in range(-98, 99, 7)]
    m.tube(band, [(0.015, 0.008)] * len(band), H, "hat", sides=8, ink=FINE, across=(0, 1, 0))
    for side, _ in SIDES:
        middle = Vector((side * (SPAN.x + 0.066), 0.0, 1.655))
        m.ball(middle + Vector((side * 0.020, 0, 0)), (0.026, 0.050, 0.050), H, "hat", sides=16, rows=8)
        m.ball(middle, (0.040, 0.066, 0.070), H, "band", sides=14, rows=8, tone=0.86)
        for i in range(34):
            z = 1 - 2 * (i + 0.5) / 34
            a = i * 2.39996
            out = Vector((cos(a) * (1 - z * z) ** 0.5, sin(a) * (1 - z * z) ** 0.5, z))
            if out.x * side > 0.78:
                continue
            m.ball(middle + Vector((out.x * 0.032, out.y * 0.060, out.z * 0.064)), 0.0215, H, "band", sides=7, rows=5, ink=0.0024, tone=0.95 + 0.05 * (i % 2))


@part("top.holidayknit")
def holidayknit(m):
    """The loud one: a trimmed tree on the chest, and snowflakes everywhere else."""
    cloth = knitwear(m)
    chest = on_chest(0, 1.232)
    for k, (low, high, wide) in enumerate(((-0.092, -0.020, 0.080), (-0.052, 0.020, 0.064), (-0.012, 0.060, 0.047))):
        decal(m, cloth, chest, [(-wide, low), (-wide * 0.5, low - 0.006), (0, low - 0.008), (wide * 0.5, low - 0.006), (wide, low), (wide * 0.52, mix(low, high, 0.46)), (0, high), (-wide * 0.52, mix(low, high, 0.46))], "accent", 0.88 + 0.06 * k, 0.0034 + 0.0016 * k, (0, mix(low, high, 0.3)))
    decal(m, cloth, chest, [(-0.012, -0.124), (0.012, -0.124), (0.012, -0.094), (-0.012, -0.094)], "leather", lift=0.0032)
    for k, (z, w) in enumerate(((-0.074, 0.056), (-0.034, 0.042), (0.008, 0.028))):
        crease(m, cloth, [chest(-w, z + 0.010), chest(0, z - 0.008), chest(w, z + 0.010)], 0.0026, "white", 1.0, 0.0092, 8, 1.0)
        for j, x in enumerate((-0.62, 0.0, 0.62)):
            decal(m, cloth, chest, disc(0.0085, 10, x * w, z - 0.016 + 0.010 * abs(x)), ("band", "sun", "sky")[(j + k) % 3], lift=0.0098)
    star(m, cloth, lambda x, y: chest(x, y + 0.064), 0.022, "sun", spin=0.0, lift=0.0100)
    for a, z, s in ((-46, 1.300, 0.026), (46, 1.300, 0.026), (-52, 1.180, 0.030), (52, 1.180, 0.030), (180, 1.240, 0.050), (152, 1.335, 0.022), (208, 1.335, 0.022), (150, 1.130, 0.024), (210, 1.130, 0.024)):
        snowflake(m, cloth, on_chest(a, z), s)
    for side, _ in SIDES:
        for s, a in ((3.0, 80), (5.9, 95), (4.2, 20)):
            snowflake(m, cloth, on_sleeve(side, s, a), 0.022)


@part("top.puffer")
def puffer(m):
    """A down jacket in fat quilted rolls, zipped to the chin, its hood edged in fleece."""
    shape = Mesh()
    roll = 0.066
    swell = lambda d: 0.019 * abs(sin(pi * d / roll)) ** 0.55
    heights = [1.000 + 0.011 * i for i in range(41)]
    shape.loft([([oval(TORSO, z, a, 0.018 + swell(z - 1.000) * smooth((1.47 - z) / 0.08) + over_belt(z)) for a in around(36)], torso_weights) for z in heights], "accent", ends=(True, True))
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        line, thick, blends, far = [], [], [], 0.0
        for i in range(8):
            for k in range(6 if i < 7 else 7):
                f = k / 6
                p = path[i].lerp(path[i + 1], f)
                far += (p - line[-1]).length if line else 0
                line.append(p)
                thick.append(mix(radii[i], radii[i + 1], f) + 0.020 + swell(far))
                blends.append({b: mix(weights[i].get(b, 0), weights[i + 1].get(b, 0), f) for b in {*weights[i], *weights[i + 1]}})
        shape.tube(line, thick, blends, "accent", sides=18)
    cloth = m.fuse(shape, "accent", voxel=0.0085, rounds=3, faces=5200, ease=7)
    for k in range(1, 6):
        z = 1.000 + roll * k
        for a in range(10, 350, 34):
            crease(m, cloth, [oval(TORSO, z, radians(a + b), 0.09) for b in (0, 17, 34)], 0.0026, "accent", 0.62, 0.0014, 6, 1.0)
            crease(m, cloth, [oval(TORSO, z + d, radians(a + 17 + b), 0.10) for b, d in ((0, 0.006), (2, 0.026))], 0.0030, "accent", 0.80, 0.0014, 4)
    patch(m, cloth, lambda u, v: oval(TORSO, mix(1.006, 1.424, (v + 1) / 2), radians(5.0 * u), 0.10), "trim", 1.0, 0.0050, 2, 20, 0.003)
    crease(m, cloth, [oval(TORSO, z, 0, 0.10) for z in (1.010, 1.21, 1.420)], 0.0030, "metal", 1.0, 0.0075, 20, 1.0)
    m.box(cloth.on(oval(TORSO, 1.385, 0, 0.10), 0.012)[0], (0.006, 0.004, 0.015), only("Spine2"), "metal", ink=0.0018)
    for side, _ in SIDES:
        crease(m, cloth, [oval(TORSO, z, side * radians(a), 0.10) for a, z in ((44, 1.150), (52, 1.105), (58, 1.060))], 0.0060, "trim", 1.0, 0.0030, 8, 1.0)
        cuff(m, side, 9, 0.026, 0.020, "trim", 0.010)
    ribbed_hem(m, "trim", 0.978, 0.036, 0.068)
    hood(m, "accent", "trim")
    ruff = [Vector((sin(a) * 0.112, 0.046 + cos(a) * mix(0.104, 0.160, smooth((cos(a) + 0.35) / 1.2)), mix(1.452, 1.500, smooth((cos(a) + 0.35) / 1.2)))) for a in around(40)]
    fluff(m, ruff, 0.026, only("Spine2"), "white", closed=True)


# A coat hangs straight from the shoulder: no waist drawn in and no flare, so it never reads as a dress.
COAT = [(0.580, .212, .176, .020), (0.700, .212, .176, .020), (0.820, .211, .175, .021), (0.950, .201, .160, .026), (1.050, .180, .143, .031), (1.170, .179, .143, .036),
        (1.260, .184, .143, .041), (1.330, .184, .134, .046), (1.385, .160, .115, .049), (1.422, .116, .096, .049), (1.446, .082, .078, .047)]


def on_coat(z, a, grow=0.0):
    # Eased out over the buckle of the belt beneath.
    buckle = 0.027 * smooth(1.6 - turn(a) / radians(17)) * smooth(1.7 - abs(z - 1.030) / 0.040)
    return oval(COAT, z, a, grow + buckle, 2.5)


def coat_weights(point):
    """The body above the hips; below them each side goes with its leg."""
    loose = smooth((1.00 - point.z) / 0.15) * 0.90
    left = smooth(0.5 + point.x / 0.16)
    low = {"Hips": 1 - loose, "LeftUpLeg": loose * left, "RightUpLeg": loose * (1 - left)}
    high, f = torso_weights(point), smooth((point.z - 0.98) / 0.10)
    return {bone: mix(low.get(bone, 0), high.get(bone, 0), f) for bone in {*low, *high}}


def split(low, wide, shut=0.98):
    """How far the fronts stand apart, in radians: buttoned down to `shut`, then parted `wide` degrees at the hem."""
    return lambda z: radians(0.08 + wide * smooth((shut - z) / max(shut - low, 0.01)))


def coat_body(m, low, gap, paint="accent", high=1.436):
    """One straight cloth from the neck to `low`, lined, parted in front by `gap(z)`."""
    heights = [mix(high, low, i / 22) for i in range(23)]
    fold = lambda z, a: 0.0030 * smooth((1.22 - z) / 0.1) * sin(z * 60 + 3 * abs(turn(a))) * (0.4 + 0.6 * abs(sin(a)))
    first = len(m.faces)
    outer = [([on_coat(z, a, fold(z, a)) for a in around(60, gap(z), 2 * pi - gap(z))], coat_weights) for z in heights]
    inner = [([on_coat(z, a, -0.013) for a in around(60, gap(z), 2 * pi - gap(z))], coat_weights) for z in reversed(heights)]
    m.loft([*outer, *inner, outer[0]], paint, closed=False, tone=[1.0] * 23 + [0.55] * 23 + [1.0])
    return Cloth(m, first)


def winter_sleeves(m, paint="accent", grow=0.0, folds=True):
    """Full sleeves to the wrist, set in square at the shoulder."""
    shape = Mesh()
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        shape.tube(path[:9], [r + g + grow for r, g in zip(radii, (0.026, 0.032, 0.031, 0.028, 0.027, 0.028, 0.029, 0.030, 0.034))], weights[:9], paint, sides=18)
    cloth = m.fuse(shape, paint, faces=1900, ease=6, crumple=crumpled(9, 0))
    if folds:
        for side, _ in SIDES:
            for s, a, b, drop in ((4.2, 8, 96, 0.34), (4.9, -34, 58, 0.22), (5.6, 4, 84, -0.26), (6.6, 20, 88, 0.18), (1.6, 40, 100, 0.3)):
                crease(m, cloth, [on_arm(side, s, a), on_arm(side, s + drop * 0.35, (a + b) / 2), on_arm(side, s + drop, b)], 0.0048, paint, 0.76)
    return cloth


def front_edges(m, low, gap, paint="accent", thick=0.0062, tone=0.86, high=1.40):
    for side, _ in SIDES:
        binding(m, [on_coat(z, side * gap(z), 0.002) for z in [mix(high, low, i / 14) for i in range(15)]], paint, thick, tone, coat_weights)


def coat_hem(m, low, gap, paint="accent", thick=0.0060, tone=0.84):
    binding(m, [on_coat(low + 0.002, a, 0.001) for a in around(50, gap(low), 2 * pi - gap(low))], paint, thick, tone, coat_weights)


def coat_seams(m, cloth, low, paint="accent"):
    """Side seams and the vent behind."""
    for side, _ in SIDES:
        crease(m, cloth, [on_coat(z, side * radians(96), 0.04) for z in (1.16, 1.00, low + 0.01)], 0.0019, paint, 0.66, 0.0014, 10, 1.0)
    crease(m, cloth, [on_coat(z, pi, 0.04) for z in (1.38, 1.15, low + 0.01)], 0.0019, paint, 0.66, 0.0014, 12, 1.0)
    crease(m, cloth, [on_coat(z, pi, 0.04) for z in (min(low + 0.22, 0.98), low + 0.10, low + 0.005)], 0.0050, paint, 0.46, 0.0018, 8, 0.8)


def flap_pocket(m, cloth, side, a, z, wide, tall, paint="accent", bag=True):
    """A pocket under a square flap, at `a` degrees round the coat."""
    spot = lambda u, v: on_coat(z + v * tall, side * radians(a + u * wide), 0.05)
    if bag:
        patch(m, cloth, spot, paint, 0.94, 0.008, 5, 4)
    patch(m, cloth, lambda u, v: spot(u * 1.06, 0.86 + v * 0.30), paint, 1.04, 0.015 if bag else 0.007, 5, 2)
    p, out, blend = cloth.on(spot(0, 0.72), 0.019 if bag else 0.011)
    m.ball(p, (0.0085, 0.0085, 0.004), blend, "metal", facing(out), sides=10, rows=4, ink=0.0018)


def lapels(m, paint, foot=1.205, wide=1.0, trim=None, tone=0.90):
    """A broad notched collar, turned back over the chest."""
    for side, _ in SIDES:
        inner_ = curve([(0, 0.142, 1.474), (side * 0.072, 0.122, 1.474), (side * 0.100, 0.046, 1.460), (side * 0.076, -0.046, 1.424), (side * 0.036, -0.100, 1.330), (side * 0.010, -0.112, foot)], 18)
        outer_ = curve([(0, 0.178, 1.420), (side * 0.112, 0.150, 1.424), (side * 0.152, 0.046, 1.420), (side * 0.140 * wide, -0.056, 1.388), (side * 0.112 * wide, -0.108, 1.318), (side * 0.016, -0.120, foot - 0.008)], 18)
        lift = Vector((0, -0.012, 0.005))
        m.loft([([a, a + lift, a.lerp(b, 0.5) + lift * 1.6, b + lift, b], torso_weights) for a, b in zip(inner_, outer_)], paint, ends=(True, True), tone=tone, ink=FINE)
        if trim:
            binding(m, [b + lift for b in outer_], trim, 0.0046)


def fleece_cuffs(m, paint="white", thick=0.022):
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        turned_ = facing(path[8] - path[7])
        r = radii[8] + 0.026
        fluff(m, [path[8] + turned_ @ Vector((r * cos(a), r * sin(a), 0)) for a in around(16)], thick, weights[8], paint, closed=True)


def fleece_collar(m, paint="white", thick=0.031):
    fluff(m, [Vector((sin(a) * 0.098, 0.044 - cos(a) * 0.092, 1.440 - 0.016 * cos(a))) for a in around(30)], thick, only("Spine2"), paint, closed=True)


@part("top.santacoat")
def santacoat(m):
    """Red wool cut straight to the thigh, edged in fleece, under a broad belt with a square buckle."""
    low, gap = 0.830, split(0.830, 13)
    cloth = coat_body(m, low, gap)
    winter_sleeves(m)
    coat_seams(m, cloth, low)
    fleece_collar(m)
    fleece_cuffs(m)
    fluff(m, [on_coat(z, 0, 0.006) for z in (1.415, 1.34, 1.26, 1.18, 1.10, 1.075)], 0.020, torso_weights)
    for side, _ in SIDES:
        fluff(m, [on_coat(z, side * (gap(z) + 0.075), 0.004) for z in (1.005, 0.96, 0.91, 0.865)], 0.019, coat_weights)
    fluff(m, [on_coat(low + 0.004, a, 0.002) for a in around(52, gap(low) + 0.06, 2 * pi - gap(low) - 0.06)], 0.024, coat_weights)
    waist = both("Hips", "Spine", .3)
    first = len(m.faces)
    m.loft([([on_coat(1.036 + dz, a, g) for a in around(44)], waist) for dz, g in ((-0.030, -0.004), (-0.028, 0.011), (0.028, 0.011), (0.030, -0.004))], "leather", ink=INK)
    strap = Cloth(m, first)
    for dz in (-0.020, 0.020):
        for a in range(20, 340, 40):
            stitches(m, strap, [on_coat(1.036 + dz, radians(a + b), 0.06) for b in (0, 20, 39)], "leather", 1.7, 0.016, 0.0014)
    front = on_coat(1.036, 0, 0.017)
    frame = [front + Vector((0.042 * bend(cos(a), 6), -0.004, 0.038 * bend(sin(a), 6))) for a in around(24)]
    m.tube([*frame, frame[0]], [0.0085] * 25, waist, "metal", sides=8, ends=(False, False), ink=0.0028)
    m.tube([front + Vector((-0.038, -0.005, 0)), front + Vector((0, -0.012, 0)), front + Vector((0.034, -0.007, 0))], [0.0048] * 3, waist, "metal", sides=6, ink=0.0018)
    for side, _ in SIDES:
        flap_pocket(m, cloth, side, 52, 0.930, 14, 0.036, bag=False)


@part("top.auroracoat")
def auroracoat(m):
    """A midnight greatcoat: the northern lights woven round it above the hem, snow falling through them, and silver frogs."""
    low, gap = 0.680, split(0.680, 12)
    cloth = coat_body(m, low, gap)
    winter_sleeves(m)
    coat_seams(m, cloth, low)
    # The lights: three curtains, each hung in waves, from one front edge round to the other.
    wave = lambda k, a: 0.017 * sin(3 * a + 1.3 * k) + 0.008 * sin(7 * a + 2.1 * k)
    edges = (0.880, 0.838, 0.796, 0.758)
    for k, paint in enumerate(("top", "trim", "plum")):
        rows = []
        for i in range(4):
            row = []
            for a in around(80, 0.02, 2 * pi - 0.02):
                z = mix(edges[k] + wave(k, a), edges[k + 1] + wave(k + 1, a), i / 3)
                row.append(on_coat(z, min(max(a, gap(z)), 2 * pi - gap(z)), 0.0060))
            rows.append((row, coat_weights))
        m.loft(rows, paint, closed=False, tone=[1.0, 0.95, 0.86, 0.76], ink=0)
    for k in range(18):
        a, z, s = k * 137.5, 0.725 + 0.034 * (k * 5 % 9), (0.026, 0.017, 0.012)[k % 3]
        if turn(radians(a)) > 0.45:
            snowflake(m, cloth, lambda x, y: on_coat(z + y, radians(a) + x / 0.19, 0.03), s, "white", k, 0.0095)
    for a, z, s in ((56, 1.150, 0.018), (-60, 1.210, 0.015), (150, 1.300, 0.020), (205, 1.200, 0.026), (170, 1.080, 0.016)):
        snowflake(m, cloth, lambda x, y: on_coat(z + y, radians(a) + x / 0.17, 0.03), s)
    fleece_collar(m, thick=0.034)
    fleece_cuffs(m, thick=0.024)
    front_edges(m, low, gap, "metal", 0.0040, 1.0, 1.05)
    coat_hem(m, low, gap, "metal", 0.0050, 1.0)
    for z in (1.360, 1.290, 1.220, 1.150, 1.080):
        for g in (-1, 1):
            for d in (-0.007, 0.007):
                crease(m, cloth, [on_coat(z, 0, 0.05), on_coat(z + d * 1.4, radians(g * 11), 0.05), on_coat(z, radians(g * 20), 0.05)], 0.0036, "metal", 1.0, 0.0046, 8, 1.0)
            m.ball(cloth.on(on_coat(z, radians(g * 20), 0.05), 0.004)[0], 0.0088, torso_weights, "metal", sides=9, rows=5, ink=0.0020)
        m.ball(cloth.on(on_coat(z, 0, 0.05), 0.006)[0], (0.0105, 0.0105, 0.0125), torso_weights, "metal", sides=10, rows=6, ink=0.0022)
    for side, _ in SIDES:
        flap_pocket(m, cloth, side, 54, 0.955, 14, 0.036, bag=False)


@part("top.overcoat")
def overcoat(m):
    """A long wool overcoat worn open, with broad lapels. It goes over a slim top."""
    low = 0.640
    gap = lambda z: radians(mix(17, 21, smooth((1.0 - z) / 0.3)))
    cloth = coat_body(m, low, gap)
    winter_sleeves(m)
    coat_seams(m, cloth, low)
    lapels(m, "accent", 1.180, 1.0, "trim", 0.88)
    front_edges(m, low, gap, high=1.18)
    coat_hem(m, low, gap)
    for side, _ in SIDES:
        flap_pocket(m, cloth, side, 58, 0.930, 14, 0.036, bag=False)
        for z in (1.140, 1.060, 0.980):
            button(m, cloth, on_coat(z, side * radians(30), 0.05), "metal", 0.0120)
        cuff(m, side, 9, 0.030, 0.020, "accent", 0.010, 0.88)


@part("top.peacoat")
def peacoat(m):
    """Heavy navy wool to the hip: two rows of big buttons under a collar made to be turned up."""
    low, gap = 0.880, split(0.880, 3)
    cloth = coat_body(m, low, gap)
    winter_sleeves(m)
    coat_seams(m, cloth, low)
    lapels(m, "accent", 1.215, 1.10)
    coat_hem(m, low, gap)
    # It laps over to the left.
    crease(m, cloth, [on_coat(z, radians(31), 0.05) for z in (1.190, 1.04, low + 0.004)], 0.0030, "accent", 0.55, 0.0020, 12, 1.0)
    for z in (1.165, 1.080, 0.995, 0.925):
        for g in (-1, 1):
            button(m, cloth, on_coat(z, radians(g * 22), 0.05), "metal", 0.0135)
    for side, _ in SIDES:
        cuff(m, side, 9, 0.030, 0.018, "accent", 0.009, 0.88)
        crease(m, cloth, [on_coat(z, side * radians(a), 0.05) for a, z in ((56, 1.045), (62, 0.995), (68, 0.945))], 0.0070, "accent", 0.55, 0.0030, 8, 1.0)


@part("top.parka")
def parka(m):
    """A field parka to the thigh: a fleece-edged hood, a storm flap, a drawcord and four deep pockets."""
    low, gap = 0.835, split(0.835, 5, 0.92)
    cloth = coat_body(m, low, gap)
    winter_sleeves(m, grow=0.004)
    coat_seams(m, cloth, low)
    coat_hem(m, low, gap, thick=0.0085)
    patch(m, cloth, lambda u, v: on_coat(mix(0.900, 1.415, (v + 1) / 2), radians(2 + 9 * u), 0.05), "accent", 1.06, 0.0075, 3, 18)
    for z in (1.375, 1.270, 1.165, 1.060, 0.950):
        button(m, cloth, on_coat(z, radians(2), 0.05), "metal", 0.0100, 0.0095)
    cord = [cloth.on(on_coat(1.045, a, 0.05), 0.003)[0] for a in around(40, 0.25, 2 * pi - 0.20)]
    m.tube(cord, [0.0044] * 40, [coat_weights(p) for p in cord], "trim", sides=6, ink=0.0020)
    for g in (-1, 1):
        p = cloth.on(on_coat(1.045, g * 0.22, 0.05), 0.008)[0]
        m.tube([p, p + Vector((g * 0.006, -0.004, -0.035)), p + Vector((g * 0.010, -0.002, -0.070))], [0.0040] * 3, both("Hips", "Spine", .4), "trim", sides=6, ink=0.0018)
        m.ball(p + Vector((g * 0.010, -0.002, -0.072)), (0.0065, 0.0065, 0.0095), both("Hips", "Spine", .4), "metal", sides=8, rows=5, ink=0.0018)
    for side, _ in SIDES:
        flap_pocket(m, cloth, side, 44, 1.235, 14, 0.042)
        flap_pocket(m, cloth, side, 48, 0.945, 17, 0.056)
        cuff(m, side, 9, 0.032, 0.020, "accent", 0.011, 0.86)
        patch(m, cloth, lambda u, v: on_coat(1.372 + v * 0.016, side * radians(70 + 22 * u), 0.05), "accent", 0.90, 0.005, 4, 2)
    hood(m, "accent", "trim")
    fluff(m, [Vector((sin(a) * 0.116, 0.046 + cos(a) * mix(0.106, 0.164, smooth((cos(a) + 0.35) / 1.2)), mix(1.450, 1.500, smooth((cos(a) + 0.35) / 1.2)))) for a in around(40)], 0.030, only("Spine2"), "white", closed=True)


@part("top.mackinaw")
def mackinaw(m):
    """A lumberjack's coat in big checks, with a fleece collar and square pockets."""
    low, gap = 0.900, split(0.900, 3, 0.95)
    step, band_ = 0.082, 0.036
    first = len(m.faces)
    coat_body(m, low, gap)
    for d in (0.0, band_):
        for k in range(8):
            m.cut(first, (0, 0, low + 0.022 + step * k + d), (0, 0, 1), lambda p: True)
        # Bands down the front and back lie across it; those down the sides, from front to back.
        for k in range(-3, 4):
            m.cut(first, (step * k + d - band_ / 2, 0, 0), (1, 0, 0), lambda p: abs(p.x) < 0.150)
            m.cut(first, (0, 0.035 + step * k + d - band_ / 2, 0), (0, 1, 0), lambda p: abs(p.x) >= 0.150)
    for n in range(first, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        if ((c.z - low - 0.022) % step < band_) or (((c.x if abs(c.x) < 0.150 else c.y - 0.035) + band_ / 2) % step < band_):
            m.paints[n] = "trim"
    cloth = Cloth(m, first)
    second = len(m.faces)
    winter_sleeves(m, folds=False)
    arms = {side: (limb(side)[1][0], (limb(side)[1][3] - limb(side)[1][1]).normalized()) for side, _ in SIDES}

    def across(p):
        """How far a point of a sleeve lies from the middle of the arm, to the front and outward."""
        side = 1 if p.x > 0 else -1
        path = limb(side)[1]
        a, b = min(zip(path, path[1:]), key=lambda s: (p - (s[0] + s[1]) / 2).length)
        way = (b - a).normalized()
        off = p - a - way * (p - a).dot(way)
        out = way.cross(Vector((0, 1, 0))).normalized()
        return off.y, off.dot(out)

    def round_arm(p):
        """One of four faces of the sleeve, each with a band down its middle."""
        y, x = across(p)
        return abs(x if abs(y) > abs(x) else y) < band_ * 0.42
    for d in (0.0, band_):
        for side, _ in SIDES:
            root, way = arms[side]
            for k in range(7):
                m.cut(second, root + way * (0.02 + step * k + d), way, lambda p: p.x * side > 0)
    for n in range(second, len(m.faces)):
        c = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
        root, way = arms[1 if c.x > 0 else -1]
        if (((c - root).dot(way) - 0.02) % step < band_) or round_arm(c):
            m.paints[n] = "trim"
    coat_hem(m, low, gap, "trim", 0.0070, 0.9)
    front_edges(m, low, gap, "trim", 0.0050, 0.9, 1.40)
    for z in (1.330, 1.240, 1.150, 1.060, 0.970):
        button(m, cloth, on_coat(z, radians(7), 0.05), "leather", 0.0125)
    for side, _ in SIDES:
        flap_pocket(m, cloth, side, 44, 1.245, 14, 0.040, "trim")
        flap_pocket(m, cloth, side, 50, 0.985, 16, 0.046, "trim")
        cuff(m, side, 9, 0.030, 0.018, "trim", 0.010, 0.9)
        path = curve([Vector((0, 0.128, 1.466)), Vector((side * 0.066, 0.108, 1.466)), Vector((side * 0.104, 0.044, 1.456)), Vector((side * 0.092, -0.044, 1.424)), Vector((side * 0.046, -0.094, 1.372))], 12)
        fluff(m, path, 0.029, only("Spine2"), "white")


@part("extra.giftpack")
def giftpack(m):
    """A red sack on the back, tied with ribbon and full to the top: presents, a candy cane and a parol."""
    chest = both("Spine1", "Spine2")
    center = oval(TORSO, 1.200, pi, 0.128)
    place = lambda x, y, z: center + Vector((x, y, z))
    first = len(m.faces)
    m.loft([([place(0.128 * s * bend(cos(a), 2.5) * (1 + 0.02 * cos(9 * a) * g), 0.084 * d * bend(sin(a), 2.5) * (1 + 0.02 * cos(9 * a) * g), z) for a in around(36)], chest)
            for z, s, d, g in ((-0.150, 0.66, 0.62, 0), (-0.142, 0.88, 0.86, 0), (-0.100, 1.06, 1.08, 0), (-0.030, 1.10, 1.14, 0), (0.040, 1.02, 1.02, 0.6), (0.086, 0.88, 0.86, 1.4), (0.104, 0.86, 0.84, 1.4), (0.136, 1.02, 1.02, 1.4), (0.140, 0.96, 0.95, 1.4), (0.110, 0.80, 0.78, 0))],
           "accent", ends=(True, True), tone=[0.7, 0.84, 0.95, 1, 1, 0.86, 0.80, 1, 0.9, 0.55])
    sack = Cloth(m, first)
    for a, low, high, lean in ((35, -0.120, -0.040, 7), (145, -0.120, -0.030, -7), (70, 0.076, 0.020, 4), (112, 0.076, 0.010, -4), (12, 0.070, 0.0, 5), (168, 0.070, 0.0, -5)):
        crease(m, sack, [place(0.25 * cos(radians(a + b)), 0.25 * sin(radians(a + b)), z) for b, z in ((0, low), (lean * 0.4, (low + high) / 2), (lean, high))], 0.0060, "accent", 0.74)
    m.loft([([place((0.115 + g) * bend(cos(a), 2.5), (0.075 + g) * bend(sin(a), 2.5), 0.095 + z) for a in around(36)], chest) for z, g in ((-0.012, -0.004), (-0.010, 0.007), (0.010, 0.007), (0.012, -0.004))], "band", ink=FINE)
    snowflake(m, sack, lambda x, y: place(x, 0.2, -0.045 + y), 0.056, "white", 0.0, 0.0034)
    # Presents, each with its ribbon.
    for x, y, z, size, spin, paint, tape in ((-0.052, 0.012, 0.166, 0.048, 14, "trim", "sun"), (0.056, -0.004, 0.156, 0.042, -18, "sky", "white"), (0.004, 0.034, 0.196, 0.036, 34, "white", "band")):
        turned_ = Matrix.Rotation(radians(spin), 3, "Z") @ Matrix.Rotation(radians(spin * 0.4), 3, "Y")
        mid = place(x, y, z)
        m.box(mid, (size, size, size), chest, paint, turned_, soft=0.10, ink=FINE)
        m.box(mid, (size * 1.025, size * 0.20, size * 1.025), chest, tape, turned_, soft=0.10, ink=0)
        m.box(mid, (size * 0.20, size * 1.030, size * 1.030), chest, tape, turned_, soft=0.10, ink=0)
        knot = mid + turned_ @ Vector((0, 0, size * 1.06))
        for g in (-1, 1):
            loop = [knot + turned_ @ Vector((g * size * u, 0, size * v)) for u, v in ((0, 0), (0.34, 0.34), (0.70, 0.36), (0.66, 0.06), (0, 0))]
            m.tube(curve(loop, 9), [(0.0085, 0.0035)] * 10, chest, tape, sides=6, ink=0.0020, across=(0, 1, 0))
    cane = curve([place(0.098, 0.030, 0.090), place(0.104, 0.030, 0.200), place(0.106, 0.030, 0.262), place(0.122, 0.030, 0.296), place(0.150, 0.030, 0.294), place(0.162, 0.030, 0.264)], 24)
    m.tube(cane, [0.0120] * 25, chest, "white", sides=10, ink=FINE)
    stick = Cloth(m, len(m.faces) - 24 * 10 - 2)
    for k in range(1, 23, 3):
        p, way = cane[k], (cane[k + 1] - cane[k - 1]).normalized()
        ring(m, p, 0.0118, 0.0118, 0.0044, chest, "band", facing(way + Vector((0.25, 0, 0.1))), n=12, ink=0)
    # The parol: a star of paper with a point toward you, a hoop and two tails, hung at the side.
    heart = place(-0.172, 0.040, -0.030)
    out = Vector((-0.55, 0.835, 0)).normalized()
    across = Vector((0, 0, 1)).cross(out).normalized()
    at_ = lambda x, y, d=0.0: heart + across * x + Vector((0, 0, y)) + out * d
    rim = [(r * sin(t), r * cos(t)) for k, t in enumerate(around(10)) for r in ((0.028 if k % 2 else 0.070),)]
    for k in range(10):
        a, b = rim[k], rim[(k + 1) % 10]
        for d in (0.024, -0.024):
            m.add([at_(0, 0, d), at_(*a), at_(*b)], [(0, 1, 2) if d > 0 else (0, 2, 1)], chest, "sun" if k % 2 else "band", 1.0 if k % 2 else 0.95, 0)
    m.tube([at_(*rim[k % 10]) for k in range(11)], [0.0032] * 11, chest, "metal", sides=5, ends=(False, False), ink=0.0020)
    hoop = [at_(0.074 * sin(t), 0.074 * cos(t)) for t in around(26)]
    m.tube([*hoop, hoop[0]], [0.0036] * 27, chest, "metal", sides=6, ends=(False, False), ink=0.0020)
    for g in (-1, 1):
        foot = at_(0.070 * sin(g * 0.8 * pi), 0.070 * cos(g * 0.8 * pi))
        m.ball(foot, 0.0095, chest, "white", sides=8, rows=5, ink=0.0020)
        for j in (-1, 0, 1):
            m.tube([foot, foot + across * (0.008 * j) + Vector((0, 0, -0.034)), foot + across * (0.015 * j) + Vector((0, 0, -0.070))], [(0.0030, 0.0024), (0.0050, 0.0024), (0.0056, 0.0020)], chest, "sun" if j else "white", sides=6, ink=0.0016)
    m.tube([at_(0, 0.074), place(-0.128, 0.012, 0.092)], [0.0026] * 2, chest, "metal", sides=5, ink=0.0014)
    for side, _ in SIDES:
        line = curve([place(side * 0.080, -0.060, 0.120), Vector((side * 0.100, 0.060, 1.482)), oval(TORSO, 1.385, side * radians(48), 0.042), oval(TORSO, 1.270, side * radians(62), 0.044),
                      oval(TORSO, 1.165, side * radians(96), 0.044), place(side * 0.100, -0.050, -0.100)], 20)
        m.tube(line, [(0.0195, 0.0085)] * 21, [torso_weights(p) for p in line], "leather", sides=10, ink=FINE)


# --- worn on the back -------------------------------------------------------------------------

def pack_straps(m, top, foot, paint="leather"):
    """Two straps, from `top(side)` on the bag, over the shoulders and under the arms to `foot(side)`."""
    for side, _ in SIDES:
        line = curve([top(side), Vector((side * 0.100, 0.060, 1.482)), oval(TORSO, 1.385, side * radians(48), 0.042), oval(TORSO, 1.270, side * radians(62), 0.044),
                      oval(TORSO, 1.165, side * radians(96), 0.044), foot(side)], 20)
        m.tube(line, [(0.0195, 0.0085)] * 21, [torso_weights(p) for p in line], paint, sides=8, ink=FINE)


@part("back.daypack")
def daypack(m):
    """A round-topped school bag with a zip, a pocket and a hemp leaf sewn on."""
    chest = both("Spine1", "Spine2")
    center = oval(TORSO, 1.215, pi, 0.122)
    place = lambda x, y, z: center + Vector((x, y, z))
    first = len(m.faces)
    m.loft([([place(0.128 * s * bend(cos(a), 2.9), 0.076 * d * bend(sin(a), 2.9), z) for a in around(28)], chest)
            for z, s, d in ((-0.158, 0.80, 0.70), (-0.150, 0.95, 0.92), (-0.100, 1.03, 1.08), (0.000, 1.03, 1.06), (0.080, 0.97, 0.94), (0.128, 0.80, 0.76), (0.152, 0.52, 0.48), (0.158, 0.24, 0.24))],
           "accent", ends=(True, True), tone=[0.74, 0.86, 0.96, 1, 1, 1.03, 1.05, 1.05])
    sack = Cloth(m, first)
    # The zip runs up one side, over the top and down the other.
    zip_ = [place(0.24 * cos(a), 0.030, 0.02 + 0.24 * sin(a)) for a in around(13, radians(-25), radians(205))]
    crease(m, sack, zip_, 0.0060, "leather", 0.8, 0.0030, 24, 1.0)
    crease(m, sack, zip_, 0.0018, "metal", 1.0, 0.0044, 24, 1.0)
    first = len(m.faces)
    m.loft([([place(0.096 * s * bend(cos(a), 3.2), 0.070 + 0.036 * d * bend(sin(a), 3.2), z) for a in around(24)], chest)
            for z, s, d in ((-0.142, 0.86, 0.70), (-0.134, 0.98, 0.96), (-0.080, 1.02, 1.06), (-0.030, 0.98, 0.94), (-0.020, 0.92, 0.80))],
           "trim", ends=(True, True), tone=[0.78, 0.90, 1, 1.02, 0.94])
    pocket = Cloth(m, first)
    crease(m, pocket, [place(x, 0.16, -0.038) for x in (-0.078, 0, 0.078)], 0.0034, "metal", 0.95, 0.0024, 12, 1.0)
    m.ball(place(0.080, 0.112, -0.052), (0.0060, 0.0050, 0.0140), chest, "metal", sides=8, rows=5, ink=0.0016)
    hemp_print(m, sack, lambda x, y: place(x, 0.2, 0.030 + y), 0.086, "hemp", lift=0.0034)
    # A loop to carry it by.
    m.tube(curve([place(-0.034, -0.030, 0.146), place(-0.024, -0.034, 0.186), place(0.024, -0.034, 0.186), place(0.034, -0.030, 0.146)], 10), [0.0068] * 11, chest, "leather", sides=7, ink=FINE)
    pack_straps(m, lambda side: place(side * 0.076, -0.055, 0.120), lambda side: place(side * 0.100, -0.045, -0.110))


@part("back.bumble")
def bumble(m):
    """A plump bee that rides along, looking back the way you came."""
    chest = both("Spine1", "Spine2")
    center = oval(TORSO, 1.205, pi, 0.142)
    place = lambda x, y, z: center + Vector((x, y, z))
    # Round, in stripes with clean edges; `f` runs from the tail at the bottom to the top of the head.
    belly = lambda f: (0.136 * sin(pi * f) ** 0.62, 0.104 * sin(pi * f) ** 0.62, -0.160 + 0.320 * f)
    marks = (0.03, 0.14, 0.26, 0.38, 0.50, 0.97)
    for k, (low, high) in enumerate(zip(marks, marks[1:])):
        steps = 3 if k < 4 else 9
        rings = []
        for i in range(steps + 1):
            rx, ry, z = belly(mix(low, high, i / steps))
            rings.append(([place(rx * cos(a), ry * sin(a), z) for a in around(28)], chest))
        m.loft(rings, "trim" if k % 2 else "sun", ends=(k == 0, k == 4), tone=[0.80 + 0.05 * k + 0.02 * i for i in range(4)] if k < 4 else 1.0)
    m.tube([place(0, 0.010, -0.150), place(0, 0.018, -0.196)], [0.016, 0.003], chest, "trim", sides=8, ink=FINE)
    # The face looks out behind.
    skin = lambda x, z, lift=0.0: place(x, 0.104 * max(1 - (x / 0.136) ** 2 - (z / 0.170) ** 2, 0) ** 0.5 + lift, z)
    for g in (-1, 1):
        m.ball(skin(g * 0.050, 0.052), (0.0165, 0.0080, 0.0215), chest, "pupil", sides=12, rows=6, ink=0)
        m.ball(skin(g * 0.050 - 0.005, 0.060, 0.0075), (0.0056, 0.0030, 0.0066), chest, "glint", sides=8, rows=4, ink=0)
        m.ball(skin(g * 0.084, 0.022), (0.0150, 0.0050, 0.0100), chest, "rose", sides=10, rows=4, ink=0)
        feeler = curve([place(g * 0.034, 0.010, 0.140), place(g * 0.046, 0.018, 0.186), place(g * 0.078, 0.034, 0.206)], 8)
        m.tube(feeler, [0.0050] * 9, chest, "trim", sides=6, ink=0.0022)
        m.ball(feeler[-1], 0.0135, chest, "trim", sides=9, rows=6, ink=FINE)
        # Wings too small to fly on.
        for lift, long, wide in ((34, 0.150, 0.050), (-4, 0.112, 0.040)):
            a = radians(lift)
            way, up = Vector((g * cos(a), 0.30, sin(a))).normalized(), Vector((-g * sin(a), 0, cos(a)))
            root, out = place(g * 0.112, 0.022, 0.010 + 0.0006 * lift), way.cross(up).normalized()
            rim = [root + way * (long * (0.5 - 0.5 * cos(t))) + up * (wide * sin(t) * (0.55 + 0.45 * (0.5 - 0.5 * cos(t)))) for t in around(16)]
            m.loft([([p + out * d for p in rim], chest) for d in (-0.005, 0.005)], "sky", ends=(True, True), ink=FINE)
    crease(m, Cloth(m, 0), [skin(x, 0.024 - 0.012 * (1 - (x / 0.022) ** 2), 0.03) for x in (-0.022, -0.011, 0, 0.011, 0.022)], 0.0034, "pupil", 1.0, 0.0024, 8, 0.6)
    pack_straps(m, lambda side: place(side * 0.066, -0.070, 0.110), lambda side: place(side * 0.090, -0.060, -0.080), "trim")


class Wing:
    """One wing's own flat space: `x` away from the spine, `z` up, `d` off its surface to the rear."""

    def __init__(self, side, name, root=(0.040, 1.300), sweep=30, bow=0.0, sway=0.12):
        self.side, self.arm, self.sway, self.bow = side, name + "Arm", sway, bow
        self.root = oval(TORSO, root[1], pi, 0.034) + Vector((side * root[0], 0, 0))
        a = radians(sweep)
        self.along, self.out = Vector((side * cos(a), sin(a), 0)), Vector((-side * sin(a), cos(a), 0))

    def at(self, x, z, d=0.0):
        return self.root + self.along * x + Vector((0, 0, z)) + self.out * (d + self.bow * (x * x + z * z))

    def moves(self, p):
        """The tips follow the arms a little, so the wings stir with every step."""
        f = self.sway * smooth((p - self.root).length / 0.60)
        return {"Spine2": 1 - f, self.arm: f} if f > 0.005 else only("Spine2")


def reach(outline, a):
    """How far an outline of (angle, distance) goes at the angle `a`, in degrees above level."""
    if a <= outline[0][0]:
        return outline[0][1]
    for k, ((a0, r0), (a1, r1)) in enumerate(zip(outline, outline[1:])):
        if a <= a1:
            before, after = outline[max(k - 1, 0)], outline[min(k + 2, len(outline) - 1)]
            f, span = (a - a0) / (a1 - a0), a1 - a0
            m0 = (r1 - before[1]) / (a1 - before[0]) * span
            m1 = (after[1] - r0) / (after[0] - a0) * span
            return ((2 * f ** 3 - 3 * f ** 2 + 1) * r0 + (f ** 3 - 2 * f ** 2 + f) * m0 + (3 * f ** 2 - 2 * f ** 3) * r1 + (f ** 3 - f ** 2) * m1)
    return outline[-1][1]


def membrane(m, wing, outline, paint, cells=(), d=0.0, thick=0.010, across=22, start=(0.0, 0.0), tone=1.0):
    """A thin wing inside `outline`, with raised panes on both faces: (from angle, to angle, from, to, paint), the last two as shares of the way out.
    No ink: thinned, it would bend less than the sheet and come through the panes."""
    low, high = outline[0][0], outline[-1][0]

    def spot(a, f, lift):
        r = reach(outline, a) * f
        return wing.at(start[0] + r * cos(radians(a)), start[1] + r * sin(radians(a)), lift)
    slab(m, lambda u, v, g: spot(mix(low, high, u), mix(0.03, 1, v), d + thick / 2 + g), across, 12, paint, wing.moves, thick, tone=tone, ink=0)
    for a0, a1, near, far, dye in cells:
        n = 6
        for face in (-1, 1):
            lift = d + face * (thick / 2 + 0.0030)
            # The gap between panes is as wide near the body as at the edge.
            def pane(i, f):
                r = max(reach(outline, (a0 + a1) / 2) * f, 0.02)
                gap = min(degrees(0.0050 / r), (a1 - a0) * 0.42)
                return spot(mix(a0 + gap, a1 - gap, i / n), f, lift)
            # Rounded at its outer end.
            rows = [[pane(i, mix(near, far - 0.05 * (far - near) * abs(2 * i / n - 1) ** 3 * 2, v)) for i in range(n + 1)] for v in (0, 0.17, 0.33, 0.5, 0.67, 0.83, 1)]
            m.loft([(row, wing.moves) for row in rows], dye, closed=False, tone=[0.86, 0.92, 0.96, 1, 1, 1, 1], ink=0)


@part("back.monarch")
def monarch(m):
    """A monarch's wings, orange panes in dark leading with a double row of spots."""
    for side, name in SIDES:
        wing = Wing(side, name, sweep=28, sway=0.07)
        fore = ((4, 0.300), (14, 0.400), (28, 0.500), (42, 0.585), (52, 0.590), (62, 0.450), (74, 0.250))
        hind = ((-84, 0.200), (-70, 0.350), (-54, 0.425), (-36, 0.425), (-18, 0.370), (0, 0.290), (10, 0.200))
        membrane(m, wing, hind, "trim", [(-79, -62, 0.41, 0.84, "accent"), (-62, -45, 0.41, 0.86, "accent"), (-45, -28, 0.41, 0.86, "accent"), (-28, -10, 0.41, 0.84, "accent"), (-74, -44, 0.10, 0.38, "band"), (-44, -12, 0.10, 0.38, "band")], d=-0.010)
        membrane(m, wing, fore, "trim", [(6, 21, 0.39, 0.86, "accent"), (21, 34, 0.39, 0.86, "accent"), (34, 47, 0.41, 0.82, "accent"), (47, 60, 0.41, 0.80, "band"), (10, 34, 0.10, 0.36, "accent"), (34, 62, 0.10, 0.38, "accent")], d=0.008)
        for outline, d, angles, far in ((fore, 0.008, range(9, 60, 6), 0.945), (hind, -0.010, range(-76, -4, 8), 0.940)):
            for k, a in enumerate(angles):
                r = reach(outline, a) * (far - 0.02 * (k % 2))
                for face in (-1, 1):
                    m.ball(wing.at(r * cos(radians(a)), r * sin(radians(a)), d + face * 0.0055), (0.0088 - 0.0020 * (k % 2), 0.0088 - 0.0020 * (k % 2), 0.0022), wing.moves, "lace", facing(wing.out), sides=8, rows=3, ink=0)
    # The slip of a body the wings are pinned to.
    line = [oval(TORSO, z, pi, 0.046) for z in (1.395, 1.350, 1.290, 1.220, 1.160)]
    m.tube(line, [0.010, 0.024, 0.026, 0.020, 0.006], only("Spine2"), "trim", sides=10)


@part("back.dewdrop")
def dewdrop(m):
    """Four long dragonfly wings, veined like leaves, a bead of dew at each tip."""
    for side, name in SIDES:
        wing = Wing(side, name, sweep=24, bow=0.06, sway=0.16)
        for lean, long, wide, d in ((34, 0.600, 0.074, 0.010), (-8, 0.500, 0.080, -0.006)):
            a = radians(lean)
            spine = lambda f, o=0.0: (cos(a) * long * f - sin(a) * o, sin(a) * long * f + cos(a) * o + 0.030 * sin(pi * f))
            half = lambda f: wide * (0.12 + 0.88 * smooth(f / 0.55)) * max(1 - max((f - 0.72) / 0.28, 0) ** 2.2, 0) ** 0.5
            def sheet(u, v, g):
                v = mix(0, 0.996, v)
                return wing.at(*spine(v, half(v) * (u * 2 - 1)), d + 0.004 + g)
            slab(m, sheet, 6, 16, "sky", wing.moves, 0.008)
            for face in (-1, 1):
                lift = d + face * 0.0062
                vein = lambda pts, r: m.tube([wing.at(*spine(*p), lift) for p in pts], r, wing.moves, "trim", sides=5, ink=0)
                vein([(f / 8 * 0.95, 0) for f in range(9)], [0.0052 - 0.0004 * k for k in range(9)])
                for k in range(1, 6):
                    f = 0.10 + 0.135 * k
                    for g in (-1, 1):
                        vein([(f, 0), (f + 0.05, g * half(f + 0.05) * 0.5), (f + 0.075, g * half(f + 0.075) * 0.92)], [0.0030, 0.0026, 0.0014])
                m.ball(wing.at(*spine(0.90, half(0.90) * 0.42), lift), (0.0170, 0.0130, 0.0034), wing.moves, "rose", facing(wing.out), sides=10, rows=4, ink=0)
            m.ball(wing.at(*spine(1.015), d), 0.0125, wing.moves, "rose", sides=10, rows=6, ink=0.0022)
    m.tube([oval(TORSO, z, pi, 0.044) for z in (1.390, 1.340, 1.280, 1.210)], [0.010, 0.023, 0.022, 0.006], only("Spine2"), "trim", sides=10)


def plume(m, wing, foot, lean, long, wide, d, paint, tone=1.0, tip=None, ink=FINE):
    """One feather from `foot`, leaning `lean` degrees above level; `tip` dyes its last third."""
    a = radians(lean)
    def ring_(f):
        w = wide * max(sin(pi * min(0.10 + 0.86 * f, 1) ** 0.80), 0.05)
        sag = -0.10 * long * f * f
        mid = (foot[0] + cos(a) * long * f - sin(a) * sag, foot[1] + sin(a) * long * f + cos(a) * sag)
        spot = lambda o, e: wing.at(mid[0] - sin(a) * o, mid[1] + cos(a) * o, d + e)
        return [spot(w, 0), spot(0, 0.0055), spot(-w, 0), spot(0, -0.0055)], wing.moves
    parts = ((0, 0.64, paint), (0.64, 1, tip)) if tip else ((0, 1, paint),)
    for low, high, dye in parts:
        steps = 6 if not tip else 4
        m.loft([ring_(mix(low, high, i / steps)) for i in range(steps + 1)], dye, ends=(low == 0, high == 1),
               tone=[tone * mix(0.84, 1.0, smooth(mix(low, high, i / steps) * 1.6)) for i in range(steps + 1)], ink=ink)


def feathered(m, size, long, middle, down, tip=None, flare=1.0, sweep=30, count=7, root=(0.040, 1.300), lean=0):
    """A pair of feathered wings, folded half open: long feathers, a second row, and down along the arm."""
    for side, name in SIDES:
        wing = Wing(side, name, root, sweep=sweep, bow=0.08)
        turned = Matrix.Rotation(radians(lean), 3, "Z")
        bone = [(p.x * size, p.y * size) for p in curve([turned @ Vector(p) for p in ((0.0, -0.010, 0), (0.120, 0.150, 0), (0.270, 0.255, 0), (0.400, 0.250, 0))], 40)]
        spot = lambda f: bone[min(max(round(f * 40), 0), 40)]
        for k in range(count):
            f = k / (count - 1)
            # The outer hand of the wing, then the inner arm; neighbours lie at different depths.
            plume(m, wing, spot(1 - 0.36 * f), mix(30 * flare, -46, f), size * mix(0.330, 0.360, sin(pi * f)), size * 0.043, 0.0032 * (k % 2), long, 1.0 - 0.06 * (k % 2), tip)
            plume(m, wing, spot(0.60 - 0.52 * f), mix(-52, -86, f), size * mix(0.335, 0.215, f), size * 0.041, 0.0032 * (k % 2) - 0.004, long, 0.97 - 0.06 * (k % 2), tip)
        for face in (-1, 1):
            for k in range(count + 2):
                f = k / (count + 1)
                plume(m, wing, spot(0.98 - 0.90 * f), mix(6, -84, f ** 0.8), size * mix(0.190, 0.165, f), size * 0.036, face * 0.0125, middle, 1.0 - 0.05 * (k % 2))
            for k in range(count):
                f = k / (count - 1)
                plume(m, wing, spot(0.97 - 0.88 * f), mix(-6, -80, f ** 0.8), size * 0.105, size * 0.033, face * 0.0215, down, 1.0 - 0.04 * (k % 2))
        line = [wing.at(*spot(i / 10)) for i in range(11)]
        m.tube(line, [size * r for r in (0.030, 0.034, 0.036, 0.036, 0.035, 0.034, 0.033, 0.032, 0.030, 0.026, 0.016)], [wing.moves(p) for p in line], down, sides=10)


@part("back.dove")
def dove(m):
    """Soft white wings, a little too big to be borrowed."""
    feathered(m, 0.92, "band", "top", "accent")


@part("back.ember")
def ember(m):
    """A firebird's wings: coal at the tips, flame at the shoulder, sparks still leaving them."""
    feathered(m, 1.10, "accent", "sun", "flame", tip="trim", flare=1.7, count=8)
    for side, name in SIDES:
        wing = Wing(side, name, sweep=30, bow=0.08)
        for x, z, r in ((0.60, 0.50, 0.0150), (0.70, 0.36, 0.0110), (0.52, 0.60, 0.0090), (0.72, 0.18, 0.0120), (0.62, 0.02, 0.0090)):
            # Each spark is a little four-sided diamond.
            c = wing.at(x, z)
            tips = [c + wing.along * r, c + wing.out * r, c - wing.along * r, c - wing.out * r, c + Vector((0, 0, r * 1.7)), c - Vector((0, 0, r * 1.7))]
            m.add(tips, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (1, 0, 5), (2, 1, 5), (3, 2, 5), (0, 3, 5)], wing.moves, "flame", 1.0, 0.0022)
        # Three tail plumes hang below, each with an eye like a peacock's.
        for lean, long in ((-66, 0.40), (-78, 0.46)):
            a = radians(lean)
            plume(m, wing, (0.0, -0.06), lean, long, 0.030, -0.018, "accent", 0.98, "trim")
            for face in (-1, 1):
                eye = lambda f: wing.at(cos(a) * long * f + sin(a) * 0.10 * long * f * f, -0.06 + sin(a) * long * f - cos(a) * 0.10 * long * f * f, -0.018 + face * 0.0062)
                m.ball(eye(0.72), (0.0170, 0.0170, 0.0026), wing.moves, "sun", facing(wing.out), sides=10, rows=4, ink=0)
                m.ball(eye(0.72) + wing.out * face * 0.0020, (0.0090, 0.0090, 0.0024), wing.moves, "flame", facing(wing.out), sides=8, rows=4, ink=0)


# --- added to a legendary by its last upgrade -------------------------------------------------

def loose_star(m, c, out, size, weights, paint="metal", n=5, inner=0.46, spin=0.0):
    """A star that hangs in the air, plump on both faces and turned toward `out`."""
    c, out = Vector(c), Vector(out).normalized()
    up = (Vector((0, 0, 1)) - out * out.z).normalized()
    side = up.cross(out)
    rim = [c + (side * sin(t + spin) + up * cos(t + spin)) * (size * (inner if k % 2 else 1.0)) for k, t in enumerate(around(2 * n))]
    count = len(rim)
    m.add([*rim, c + out * size * 0.30, c - out * size * 0.30],
          [f for k in range(count) for f in ((k, (k + 1) % count, count), ((k + 1) % count, k, count + 1))], weights, paint, 1.0, 0.0026)


def diamond(m, c, r, weights, paint, tall=1.7):
    c = Vector(c)
    tips = [c + Vector(v) * r for v in ((1, 0, 0), (0, 1, 0), (-1, 0, 0), (0, -1, 0), (0, 0, tall), (0, 0, -tall))]
    m.add(tips, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (1, 0, 5), (2, 1, 5), (3, 2, 5), (0, 3, 5)], weights, paint, 1.0, 0.0022)


@part("plus.moon")
def plus_moon(m):
    """A crescent moon risen behind the shoulders, and stars that have come off the gown to circle it."""
    back = only("Spine2")
    center, tall = Vector((0, 0.285, 1.640)), 0.400
    rows = []
    for t in around(33, radians(-128), radians(128)):
        # Horns up: thickest underneath.
        f = max(cos(t * 90 / 128), 0.0)
        wide, deep = 0.004 + 0.062 * f ** 1.1, 0.004 + 0.016 * f
        way = Vector((sin(t), 0, -cos(t)))
        mid = center + way * (tall - wide)
        rows.append(([mid + way * wide * cos(b) + Vector((0, deep * sin(b), 0)) for b in around(10)], back))
    m.loft(rows, "metal", ends=(True, True))
    for t, drop, size in ((-52, 0.10, 0.026), (52, 0.13, 0.026), (-84, 0.07, 0.018), (84, 0.05, 0.018)):
        top = center + Vector((sin(radians(t)), 0, -cos(radians(t)))) * (tall - 0.010)
        m.tube([top, top - Vector((0, 0, drop))], [0.0022, 0.0022], back, "metal", sides=5, ink=0)
        loose_star(m, top - Vector((0, 0, drop + size * 0.8)), (0, 1, 0), size, back)
    for side in (-1, 1):
        loose_star(m, center + Vector((side * 0.400, 0, 0.235)), (0, 1, 0), 0.036, back, "metal", 4, 0.30)
    hips = only("Hips")
    for k in range(22):
        f = k / 21
        a = 2 * pi * (0.08 + 1.62 * f)
        z = 0.250 + 0.640 * f
        r = mix(0.500, 0.330, f)
        spot = Vector((sin(a) * r, 0.02 - cos(a) * r * 0.86, z + 0.018 * sin(k * 2.2)))
        loose_star(m, spot, (sin(a), -cos(a), 0.1), (0.042, 0.024, 0.031)[k % 3], hips, ("metal", "white", "metal")[k % 3], (5, 4, 4)[k % 3], (0.46, 0.30, 0.34)[k % 3], k)


@part("plus.smoke")
def plus_smoke(m):
    """Violet smoke: a bank of it rolls round the hem, and three plumes climb from it and thin out."""
    def sway(p):
        f = smooth((p.z - 0.92) / 0.16)
        high = torso_weights(p)
        return {b: w for b, w in {**{b: w * f for b, w in high.items()}, "Hips": 1 - f + f * high.get("Hips", 0)}.items() if w > 0.001}

    around_ = lambda a, r, z: Vector((sin(a) * r, 0.02 - cos(a) * r * 0.84, z))
    clouds = {"accent": Mesh(), "plum": Mesh()}

    def puff(p, r, dye):
        clouds[dye].ball(p, (r, r, r * 0.88), sway(p), dye, sides=12, rows=8)
    for k in range(30):
        a = k * 2 * pi / 30
        puff(around_(a, 0.425 + 0.022 * sin(k * 2.7), 0.125 + 0.024 * sin(k * 1.9)), (0.076, 0.056, 0.068, 0.050)[k % 4], "plum" if k % 10 in (7, 8, 9) else "accent")
    for turn_, dye in ((0.6, "accent"), (0.6 + 2 * pi / 3, "plum"), (0.6 + 4 * pi / 3, "accent")):
        for k in range(46):
            f = k / 45
            # Billows, each smaller than the one below it.
            swell = 1 + 0.26 * abs(sin(f * 8.5 * pi))
            a = turn_ + 2.1 * f + 0.14 * sin(f * 9)
            puff(around_(a, mix(0.440, 0.375, f) + 0.022 * sin(f * 14), 0.170 + 0.930 * f), (0.060 * (1 - f) ** 0.8 + 0.010) * swell, dye)
    for dye, shapes in clouds.items():
        m.fuse(shapes, dye, 0.0095, 3, 3000, tone=lambda p: mix(0.86, 1.03, 0.5 + 0.5 * sin(p.z * 34 + p.x * 9)), ink=FINE)
    for k in range(9):
        p = around_(k * 2.4, mix(0.500, 0.400, k / 8), 0.38 + 0.085 * k)
        diamond(m, p, 0.0135 - 0.003 * (k % 2), sway(p), "metal")


@part("plus.flames")
def plus_flames(m):
    """The coat has caught: fire licks up from the hem, the cuffs and the collar, and never burns a stitch."""
    def tongue(foot, up, out, tall, wide, weights, curl=0.0):
        """One flame, fat below the middle and bent over at its tip, with a paler heart on its outer face."""
        up, out = Vector(up).normalized(), Vector(out).normalized()
        side = up.cross(out).normalized()
        for grow, lift, dye, ink in ((1.0, 0.0, "band", FINE), (0.72, 0.0090, "sun", 0), (0.42, 0.0170, "flame", 0)):
            rows = []
            for i in range(11):
                f = i / 10
                # Round at the foot, drawn out to a point that whips over.
                w = wide * grow * max((min(f / 0.26, 1) * (2 - min(f / 0.26, 1))) ** 0.5 * max(1 - f, 0) ** 0.85 * 1.18, 0.03)
                bow = curl * tall * (sin(f * 4.4) * 0.34 + f * f) * grow
                mid = Vector(foot) + up * (tall * (grow * f + (1 - grow) * 0.05)) + side * bow + out * (lift + 0.10 * tall * f * f)
                rows.append(([mid + side * w * cos(t) + out * w * 0.30 * sin(t) for t in around(10)], weights))
            m.loft(rows, dye, ends=(True, True), ink=ink)
    for k in range(15):
        a = 0.44 + (2 * pi - 0.88) * k / 14
        p, q = on_coat(0.748, a, 0.052), on_coat(0.748, a, 0.152)
        tongue(p, (0, 0, 1), q - p, (0.215, 0.130, 0.180, 0.115)[k % 4], (0.050, 0.036, 0.044, 0.032)[k % 4], coat_weights(p), (-1) ** (k // 2) * 0.42)
    for k in range(9):
        a = mix(radians(82), radians(278), k / 8)
        p, q = mantle(a, 0.20, 0.034), mantle(a, 0.20, 0.134)
        tongue(p, (0, 0.10, 1), q - p, (0.120, 0.175, 0.140)[k % 3], 0.036, only("Spine2"), (-1) ** k * 0.38)
    for side, _ in SIDES:
        _, path, radii, weights = limb(side)
        along = (path[8] - path[7]).normalized()
        way = facing(along)
        for k in range(6):
            t = k / 6 * 2 * pi
            out = way @ Vector((cos(t), sin(t), 0))
            tongue(path[8] + out * (radii[8] + 0.040), -along, out, (0.125, 0.090)[k % 2], 0.027, weights[8], (-1) ** k * 0.36)
    for k in range(12):
        a, z = k * 2.4 + 0.5, 0.86 + 0.052 * k
        p = on_coat(min(z, 1.40), a, 0.135)
        p.z = z
        diamond(m, p, 0.0115 - 0.003 * (k % 2), coat_weights(p), "flame")


@part("plus.halo")
def plus_halo(m):
    """A ring of light over the harvest crown, tall leaves standing in it, and buds adrift round the brim."""
    ring_at = lambda a, z=2.085, r=0.190: Vector((sin(a) * r, 0.075 - cos(a) * r * 1.02, z - 0.030 * cos(a)))
    line = [ring_at(a) for a in around(56)]
    m.tube([*line, line[0]], [0.0095] * 57, H, "metal", sides=9, ends=(False, False), ink=0.0026)
    for k in range(16):
        a = k * pi / 8
        out = Vector((sin(a), -cos(a), 0.25))
        long = 0.070 if k % 2 == 0 else 0.040
        p = ring_at(a)
        m.tube([p, p + out.normalized() * long * 0.6, p + out.normalized() * long], [0.0058, 0.0040, 0.0008], H, "metal", sides=6, ink=0.0018)
    # Tall leaves at the front and sides, taller than the crown's own.
    for a, big in ((0, 0.170), (-34, 0.140), (34, 0.140), (-72, 0.120), (72, 0.120), (180, 0.130)):
        p = hair_at(a, 36 - 9 * cos(radians(a)), 0.092) + Vector((0, 0, 0.020))
        out = (p - SKULL).normalized()
        hemp_leaf(m, p, out + Vector((0, 0, 0.1)), Vector((0, 0, 1)) + out * 0.35, big, "hemp", None, 1.04, 7)
    for k in range(7):
        a = (k + 0.5) * 2 * pi / 7
        p = Vector((sin(a) * 0.400, 0.066 - cos(a) * 0.400, 1.830 + 0.050 * sin(k * 2.3)))
        bud(m, p, Vector((sin(a) * 0.3, -cos(a) * 0.3, 1)), 0.040, H)
        diamond(m, p - Vector((0, 0, 0.040)), 0.0080, H, "metal")


@part("plus.aurora")
def plus_aurora(m):
    """The lights have left the cloth: three curtains of them drift round the coat, with ice between."""
    def weigh(p):
        f = smooth((p.z - 0.96) / 0.14)
        high = torso_weights(p)
        return {b: w for b, w in {**{b: w * f for b, w in high.items()}, "Hips": 1 - f + f * high.get("Hips", 0)}.items() if w > 0.001}
    for k, dye in enumerate(("top", "trim", "plum")):
        rows = [[], [], [], []]
        for i in range(73):
            f = i / 72
            a = k * 2 * pi / 3 + 2 * pi * 0.82 * f
            fade = sin(pi * f) ** 0.6
            r = 0.405 - 0.055 * f + 0.024 * sin(f * 26 + k)
            low = 0.560 + 0.440 * f + 0.026 * sin(f * 15 + 2 * k)
            for j, row in enumerate(rows):
                h = j / 3
                lean = r - 0.030 * h
                row.append(Vector((sin(a) * lean, 0.02 - cos(a) * lean * 0.84, low + 0.125 * fade * h + 0.002 * h)))
        # Two faces, close together, so it shows from inside as well.
        inner = [[p - Vector((p.x, p.y, 0)).normalized() * 0.006 for p in row] for row in rows]
        m.loft([(row, weigh) for row in [*rows, *reversed(inner), rows[0]]], dye, closed=False, tone=[1, 1, 0.94, 0.86, 0.86, 0.94, 1, 1, 1], ink=0)
    for k in range(14):
        a, f = k * 2.4 + 0.8, k / 13
        r = mix(0.440, 0.360, f)
        p = Vector((sin(a) * r, 0.02 - cos(a) * r * 0.84, 0.560 + 0.760 * f))
        loose_star(m, p, (sin(a), -cos(a), 0), (0.027, 0.018)[k % 2], weigh(p), "metal", 6, 0.34, 0.2 * k)


@part("plus.phoenix")
def plus_phoenix(m):
    """What the fire kept back: a second pair of wings under the first, a long bright tail, and a crest of flame."""
    feathered(m, 0.74, "sun", "accent", "flame", tip="trim", flare=0.2, sweep=48, count=6, root=(0.034, 1.130), lean=-34)
    for side, name in SIDES:
        wing = Wing(side, name, root=(0.012, 1.100), sweep=26, sway=0.0)
        for lean, long, wide, d in ((-86, 0.820, 0.036, -0.004), (-76, 0.700, 0.033, -0.010), (-66, 0.560, 0.030, -0.016)):
            a = radians(lean)
            plume(m, wing, (0.004, 0.0), lean, long, wide, d, "accent", 1.0, "trim")
            eye = lambda f: wing.at(0.004 + cos(a) * long * f + sin(a) * 0.10 * long * f * f, sin(a) * long * f - cos(a) * 0.10 * long * f * f, d)
            for f, size in ((0.86, 0.0260), (0.62, 0.0190), (0.40, 0.0150)):
                for face in (-1, 1):
                    m.ball(eye(f) + wing.out * face * 0.0062, (size, size, 0.0030), wing.moves, "sun", facing(wing.out), sides=12, rows=4, ink=0)
                    m.ball(eye(f) + wing.out * face * 0.0085, (size * 0.54, size * 0.54, 0.0026), wing.moves, "flame", facing(wing.out), sides=10, rows=4, ink=0)
        big = Wing(side, name, sweep=30, bow=0.08)
        for k, (x, z) in enumerate(((0.80, 0.50), (0.76, 0.26), (0.66, 0.66), (0.44, 0.70), (0.84, 0.38), (0.70, -0.08), (0.52, -0.24), (0.30, 0.56))):
            diamond(m, big.at(x, z), (0.0160, 0.0110, 0.0135)[k % 3], big.moves, "flame")


# --- trades: what the town's fishers, cooks and keepers wear and carry --------------------------

STEEL = "glass"


def brimmed(m, e, reach, drop, start=0.040, n=64):
    """A soft brim whose width and fall change with the bearing: `reach(a)` out from the skull and `drop(a)` down."""
    base = hair_at(0, e, 0.0).z

    def brim(a, f, under=0.0):
        p = hair_at(degrees(a), e, mix(start, reach(a), f))
        p.z = base + 0.016 + drop(a) * f ** 1.25 + under
        return p
    first = len(m.faces)
    m.loft([*[([brim(a, f) for a in around(n)], H) for f in (0, 0.2, 0.4, 0.6, 0.8, 1.0)], *[([brim(a, f, -0.011) for a in around(n)], H) for f in (1.0, 0.6, 0.2)]],
           "hat", tone=[0.74, 0.92, 1, 1, 1, 0.98, 0.62, 0.6, 0.55])
    return brim, Cloth(m, first)


@part("hat.souwester")
def souwester(m):
    """An oilskin rain hat: six panels, short over the eyes and long down the neck."""
    _, cloth = crown(m, "hat", 22, 22, 22, 0.048, 0.034, shape=lambda a, f: 0.006 * abs(cos(a * 3)) * sin(pi * f))
    back = lambda a: smooth(turn(a) / pi)
    brim, round_ = brimmed(m, 22, lambda a: mix(0.105, 0.250, back(a)), lambda a: mix(0.020, -0.165, back(a)))
    for a in range(30, 390, 60):
        crease(m, cloth, [over_hat(a, e, 0.12, 0.03) for e in (26, 44, 62, 84)], 0.0030, "hat", 0.60, 0.0016, 10, 1.0)
    for f in (0.35, 0.62, 0.86):
        for a in range(0, 360, 60):
            stitches(m, round_, [brim(radians(a + b), f, 0.04) for b in (0, 20, 40, 59)], "hat", 0.70, 0.017, 0.0017)
    binding(m, [brim(a, 1.0, -0.005) for a in around(64)], "band", 0.0070, 1.0, lambda p: H, True)
    hat_band(m, 25, 0.050, "band", 0.012, 0.004)
    # The shine of wax.
    crease(m, cloth, [over_hat(a, 52, 0.12, 0.03) for a in (-52, -38, -24)], 0.0110, "hat", 1.4, 0.0018)


def stiff_crown(m, e, lift, rows, paint, tone=1.0, n=64):
    """A crown standing up from the ring at elevation `e`: rows of (height, scale, how far back). Gives that ring's place."""
    base = [hair_at(degrees(a), e, lift) for a in around(n)]
    low = sum(base, Vector()) / n
    m.loft([([low + (p - low) * s + Vector((0, y, z)) for p in base], H) for z, s, y in rows], paint, ends=(False, True), tone=tone)
    return base, low


@part("hat.skipper")
def skipper(m):
    """A captain's cap: a wide white top, a dark band with a gold anchor and a short black peak."""
    stiff_crown(m, 24, 0.044, ((-0.012, 0.95, 0), (-0.012, 1.0, 0), (0.058, 1.0, 0), (0.060, 0.97, 0)), "band")
    stiff_crown(m, 24, 0.044, ((0.050, 0.98, 0), (0.072, 1.06, 0), (0.104, 1.20, 0.004), (0.128, 1.23, 0.008), (0.156, 1.16, 0.012), (0.178, 0.80, 0.012), (0.186, 0.30, 0.010)), "hat",
                [0.72, 0.84, 0.94, 1, 1.03, 1.05, 1.05])
    peak = lambda a, f, g=0.0: hair_at(degrees(a), 24, mix(0.040, 0.140 - 0.080 * (a / radians(56)) ** 2, f)) + Vector((0, 0, -0.040 * f ** 1.4 - 0.008 + g))
    angles = [radians(-56 + 112 * i / 20) for i in range(21)]
    m.loft([*[([peak(a, f) for a in angles], H) for f in (0, 0.35, 0.7, 1.0)], *[([peak(a, f, -0.010) for a in angles], H) for f in (1.0, 0.6, 0.0)]], "pupil", closed=False, tone=[1.2, 1.5, 1.7, 1.5, 1, 1, 1])
    # A gold cord over the peak, with a button at each end.
    cord = [hair_at(a, 24, 0.056) + Vector((0, 0, 0.004)) for a in range(-64, 65, 8)]
    m.tube(cord, [0.0062] * len(cord), H, "metal", sides=7, ink=0.0020)
    for end in (cord[0], cord[-1]):
        m.ball(end, 0.0115, H, "metal", sides=10, rows=6, ink=0.0020)
    c = hair_at(0, 24, 0.052) + Vector((0, 0, 0.056))
    at_ = lambda x, z: c + Vector((x, 0.10 * x * x / 0.03, z))
    m.tube([at_(0, z) for z in (-0.024, 0.0, 0.022)], [0.0050] * 3, H, "metal", sides=7, ink=0.0020)
    m.tube([at_(x, 0.013) for x in (-0.013, 0, 0.013)], [0.0040] * 3, H, "metal", sides=6, ink=0.0018)
    m.tube([at_(0.026 * sin(t), -0.004 - 0.022 * cos(t)) for t in around(9, -1.45, 1.45)], [0.0046] * 9, H, "metal", sides=6, ink=0.0020)
    ring(m, at_(0, 0.030), 0.0075, 0.0075, 0.0030, H, "metal", Matrix.Rotation(pi / 2, 3, "X"), n=12, ink=0.0016)


@part("hat.boater")
def boater(m):
    """A flat straw boater with a striped ribbon."""
    rows = ((0.0, 1.0, 0), *((0.018 * k, 1.004 + 0.008 * (k % 2), 0) for k in range(1, 8)), (0.140, 0.97, 0), (0.147, 0.72, 0), (0.151, 0.40, 0), (0.153, 0.12, 0))
    base, low = stiff_crown(m, 27, 0.044, rows, "hat", [0.8 + 0.2 * (k % 2) for k in range(9)] + [0.98, 1.06, 1.0])
    place = lambda k, s, z: low + (base[k] - low) * s + Vector((0, 0, z))
    m.loft([*[([place(k, s, z + 0.002 * (i % 2)) for k in range(64)], H) for i, (s, z) in enumerate(((0.98, 0.004), (1.10, 0.005), (1.22, 0.005), (1.34, 0.005), (1.46, 0.004)))],
            *[([place(k, s, -0.008) for k in range(64)], H) for s in (1.46, 1.2, 0.98)]], "hat", tone=[0.8, 1, 0.92, 1.02, 0.96, 0.64, 0.6, 0.55])
    for z, tall, paint in ((0.036, 0.029, "band"), (0.036, 0.008, "trim")):
        grow = 1.030 if paint == "band" else 1.042
        m.loft([([place(k, g, z + dz) for k in range(64)], H) for dz, g in ((-tall, 0.99), (-tall, grow), (tall, grow), (tall, 0.99))], paint, ink=FINE if paint == "band" else 0)
    knot = place(16, 1.06, 0.036)
    for g in (-1, 1):
        m.ball(knot + Vector((0.004, g * 0.022, 0)), (0.0075, 0.021, 0.017), H, "band", sides=10, rows=6, ink=0.0024)
    m.ball(knot + Vector((0.004, 0, 0)), (0.010, 0.008, 0.012), H, "trim", sides=8, rows=5, ink=0.0020)


@part("hat.diner")
def diner(m):
    """A counter cook's folded paper cap, tipped forward."""
    n = 64
    base = [hair_at(degrees(a), 40, 0.046) for a in around(n)]
    low = sum(base, Vector()) / n
    lean = Matrix.Rotation(radians(7), 3, "X")

    def place(p, z, s, g=0.0):
        off = p - low
        return low + lean @ Vector((off.x * s * (1 + g), off.y * (1 + g) * (1 + 0.10 * z / 0.12), z + 0.020 * (off.y / 0.2) ** 2 * (z > 0.05)))
    first = len(m.faces)
    m.loft([([place(p, z, s) for p in base], H) for z, s in ((-0.012, 1.0), (0.020, 0.98), (0.056, 0.88), (0.086, 0.68), (0.104, 0.42), (0.100, 0.20))], "white", ends=(False, True), tone=[0.90, 1, 1.02, 1.04, 1.06, 0.8])
    m.loft([([place(p, z, s, g) for p in base], H) for z, s, g in ((-0.016, 1.0, -0.02), (-0.016, 1.0, 0.030), (0.040, 0.96, 0.036), (0.041, 0.94, 0.0))], "white", tone=[0.7, 0.98, 1.05, 0.8], ink=FINE)
    fold = Cloth(m, first)
    for z in (0.000, 0.026):
        m.loft([([place(p, z + dz, 0.99, g) for p in base], H) for dz, g in ((-0.005, 0.030), (-0.004, 0.040), (0.004, 0.041), (0.005, 0.030))], "band", ink=0)
    p, out, _ = fold.on(place(base[0], 0.012, 1.0, 0.3), 0.006)
    m.ball(p, (0.022, 0.022, 0.005), H, "band", facing(out), sides=16, rows=4, ink=0.0020)


@part("hat.mask")
def mask(m):
    """A diving mask pushed up on the hair, its snorkel at the left ear."""
    line = lambda a: mix(36, 4, smooth(turn(a) / pi))
    m.loft([([hair_at(degrees(a), line(a), 0.078 + g) + Vector((0, 0, dz)) for a in around(56)], H) for dz, g in ((-0.015, -0.010), (-0.014, 0.006), (0.014, 0.006), (0.015, -0.010))], "pupil", ink=FINE, tone=1.5)
    c = hair_at(0, 38, 0.088)
    out = (c - SKULL).normalized()
    out = (out + Vector((0, -0.25, 0))).normalized()
    side_ = Vector((1, 0, 0))
    up = side_.cross(out) * -1
    up = up if up.z > 0 else -up
    shape = lambda t, s: side_ * (0.122 * s * bend(cos(t), 3.0)) + up * (0.062 * s * bend(sin(t), 3.0) - 0.020 * s * max(0, 1 - abs(cos(t)) * 3.2) * (sin(t) < 0) * -1)
    row = lambda s, d: [c + shape(t, s) + out * (d - 1.6 * shape(t, s).x ** 2) for t in around(44)]
    m.loft([(row(s, d), H) for s, d in ((0.94, -0.030), (1.05, -0.012), (1.08, 0.014), (1.04, 0.026), (0.92, 0.027), (0.90, 0.014))], "band", tone=[0.7, 0.9, 1, 1.08, 1.0, 0.7])
    m.loft([(row(s, 0.017), H) for s in (0.93, 0.5, 0.05)], "sky", ends=(False, True), tone=[1.0, 1.25, 1.35], ink=0)
    for x, w in ((-0.062, 0.016), (-0.032, 0.007)):
        m.add([c + side_ * (x + dx) + up * dz + out * (0.020 - 1.6 * (x + dx) ** 2) for dx, dz in ((0.030, 0.042), (0.030 + w, 0.042), (w, -0.034), (0, -0.034))], [(0, 1, 2, 3)], H, "glint", 1.0, 0)
    # The snorkel, held by the strap.
    ear = hair_at(80, 16, 0.104)
    pipe = curve([ear + Vector((0.004, -0.070, -0.130)), ear + Vector((0.010, -0.010, -0.120)), ear + Vector((0.012, 0.008, -0.050)), ear, ear + Vector((-0.006, 0.016, 0.110)), ear + Vector((-0.020, 0.030, 0.200))], 16)
    m.tube(pipe, [0.0125] * 17, H, "accent", sides=10, ink=FINE)
    m.tube([pipe[-2], pipe[-1] + (pipe[-1] - pipe[-2]) * 0.6], [0.0165, 0.0165], H, "sun", sides=10, ink=FINE)
    m.ball(pipe[0], (0.016, 0.013, 0.013), H, "pupil", sides=9, rows=5, ink=0.0020, tone=1.5)


@part("face.pipe")
def pipe(m):
    """A briar pipe at the corner of the mouth."""
    lip = on_face(0.052, 1.512, 0.002)
    stem = curve([lip + Vector((-0.004, 0.012, 0.002)), lip + Vector((0.010, -0.028, -0.004)), lip + Vector((0.026, -0.066, -0.026)), lip + Vector((0.034, -0.090, -0.034))], 8)
    m.tube(stem, [mix(0.0062, 0.0092, i / 8) for i in range(9)], H, "pupil", sides=8, ink=0.0024, tone=1.5)
    bowl = stem[-1] + Vector((0.002, -0.010, -0.004))
    up = lambda z: bowl + Vector((0.10 * z, -0.18 * z, z))
    m.tube([up(z) for z in (-0.020, -0.014, 0.004, 0.034, 0.042, 0.040, 0.030)], [0.010, 0.020, 0.0265, 0.0250, 0.0225, 0.0165, 0.0150], H, "wood", sides=14, ink=FINE, tone=[0.8, 0.85, 0.95, 1.05, 1.1, 0.7, 0.4])
    ring(m, up(0.032), 0.0255, 0.0255, 0.0024, H, "metal", n=16, ink=0)
    m.ball(up(0.034), (0.0145, 0.0145, 0.005), H, "clay", sides=10, rows=4, ink=0, tone=0.8)


def fish(m, nose, along, flat, size, weights, paint, belly_="white"):
    """A fish from its nose down `along`, seen side-on from `flat`."""
    along, flat = Vector(along).normalized(), Vector(flat)
    flat = (flat - along * flat.dot(along)).normalized()
    fin = along.cross(flat)
    spot = lambda s, u, v=0.0: Vector(nose) + (along * s + fin * u + flat * v) * size
    rows = ((0.0, .012, .012), (0.05, .055, .035), (0.16, .108, .055), (0.32, .135, .062), (0.50, .115, .052), (0.68, .066, .032), (0.80, .034, .018), (0.86, .036, .012))
    first = len(m.faces)
    m.loft([([spot(s, w * cos(t), d * sin(t)) for t in around(16)], weights) for s, w, d in rows], paint, ends=(True, True), ink=FINE,
           tone=[lambda p, s=s: 1.0 + 0.16 * (sin(s * 40) > 0.4) for s, _, _ in rows])
    # The belly is pale; it is the half to the right of the spine.
    for face in range(first, len(m.faces)):
        middle = sum((m.verts[i] for i in m.faces[face]), Vector()) / len(m.faces[face])
        if (middle - spot(0, 0)).dot(fin) < -0.045 * size:
            m.paints[face] = belly_
    for tip in (-1, 1):
        points = [spot(0.82, 0.0), spot(0.98, tip * 0.135), spot(1.06, tip * 0.120), spot(0.95, tip * 0.010)]
        m.add([p + flat * (g * 0.010 * size) for g in (-1, 1) for p in points], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], weights, paint, 0.86, 0)
    points = [spot(0.24, 0.118), spot(0.36, 0.205), spot(0.56, 0.165), spot(0.60, 0.085)]
    m.add([p + flat * (g * 0.010 * size) for g in (-1, 1) for p in points], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], weights, paint, 0.86, 0)
    for g in (-1, 1):
        m.ball(spot(0.105, 0.030, g * 0.043), 0.021 * size, weights, "white", sides=9, rows=6, ink=0.0014)
        m.ball(spot(0.100, 0.030, g * 0.056), 0.013 * size, weights, "pupil", sides=8, rows=5, ink=0)
        gill = [spot(0.20 + 0.020 * cos(t), 0.075 * sin(t), g * 0.060) for t in around(7, -1.1, 1.1)]
        m.tube(gill, [0.0024] * 7, weights, paint, sides=5, tone=0.62, ink=0)


@part("extra.catch")
def catch(m):
    """Three fish on a cord, from the left hand."""
    hold, hand_ = grip(1)
    start = len(m.verts)
    c = hold + Vector((0.036, -0.004, 0))
    loop = [hold + Vector((0.004 + 0.020 * (1 - cos(t)), 0.026 * sin(t), 0.012 * cos(t))) for t in around(14)]
    m.tube([*loop, loop[0]], [0.0046] * 15, hand_, "lace", sides=6, ends=(False, False), ink=0.0018)
    for (x, y, z), way, size, paint in (((-0.020, -0.034, -0.090), (-0.16, -0.06, -1), 0.300, "sky"), ((0.030, 0.000, -0.110), (0.05, 0.0, -1), 0.350, "accent"), ((0.066, 0.034, -0.080), (0.26, 0.06, -1), 0.280, "rose")):
        nose = c + Vector((x, y, z))
        m.tube(curve([c + Vector((0, 0, -0.006)), (c + nose) / 2 + Vector((0, y * 0.2, 0)), nose - Vector((0, 0, 0.012))], 6), [0.0034] * 7, hand_, "lace", sides=5, ink=0.0014)
        fish(m, nose, way, (0.45, -1, 0), size, hand_, paint)
    held_bigger(m, start, hold, 1.25, 1)


@part("extra.rod")
def rod(m):
    """A cane rod in the left hand, held upright, with its reel, its line and a red float."""
    hold, hand_ = grip(1)
    way = Vector((0.30, -0.40, 1)).normalized()
    at_ = lambda s: hold + way * s + Vector((0, 0.10 * max(s - 0.3, 0) ** 2 * -1, 0))
    m.tube([at_(s) for s in (-0.250, -0.245, -0.060, 0.120, 0.125)], [0.014, 0.0195, 0.0175, 0.0175, 0.014], hand_, "lace", sides=10, ink=FINE, tone=[0.8, 0.9, 1, 1.05, 0.9])
    marks = [0.12 + 1.12 * i / 14 for i in range(15)]
    m.tube([at_(s) for s in marks], [mix(0.0135, 0.0050, i / 14) for i in range(15)], hand_, "wood", sides=8, ink=0.0026)
    for s, r in ((0.13, 0.0165), (0.36, 0.0145), (0.62, 0.0125), (0.88, 0.0105), (1.10, 0.0088)):
        m.tube([at_(s - 0.010), at_(s + 0.010)], [r, r], hand_, "band", sides=8, ink=0.0016)
    front = (Vector((0, -1, 0)) - way * Vector((0, -1, 0)).dot(way)).normalized()
    aside = way.cross(front)
    reel = at_(0.085) + front * 0.052
    m.tube([reel + aside * g for g in (-0.024, -0.022, -0.014, 0.014, 0.022, 0.024)], [0.030, 0.034, 0.024, 0.024, 0.034, 0.030], hand_, "metal", sides=18, ink=FINE)
    m.box((at_(0.085) + reel) / 2, (0.007, 0.007, 0.020), hand_, "metal", facing(front), ink=0.0018)
    m.tube([reel + aside * 0.024, reel + aside * 0.040, reel + aside * 0.041 + way * 0.028], [0.0045] * 3, hand_, "metal", sides=6, ink=0.0016)
    m.ball(reel + aside * 0.048 + way * 0.028, 0.0095, hand_, "pupil", sides=8, rows=5, ink=0.0018, tone=1.6)
    # The line runs through the rings and hangs from the tip.
    rings = [at_(s) + front * 0.014 for s in (0.36, 0.62, 0.88, 1.10)]
    for p in rings:
        ring(m, p, 0.0075, 0.0075, 0.0022, hand_, "metal", facing(way), n=9, ink=0.0012)
    tip = at_(1.24)
    m.tube([reel + front * 0.02, *rings, tip], [0.0016] * 6, hand_, "white", sides=4, ink=0)
    drop = tip + Vector((0.004, -0.020, -0.270))
    m.tube(curve([tip, tip + Vector((0.004, -0.016, -0.10)), drop], 8), [0.0016] * 9, hand_, "white", sides=4, ink=0)
    m.ball(drop, (0.029, 0.029, 0.033), hand_, "white", sides=12, rows=8, ink=0.0024)
    m.ball(drop + Vector((0, 0, 0.004)), (0.0300, 0.0300, 0.0305), hand_, "band", sides=12, rows=5, ink=0, base=0)
    m.tube([drop + Vector((0, 0, 0.020)), drop + Vector((0, 0, 0.056))], [0.0046, 0.0036], hand_, "band", sides=6, ink=0.0014)


@part("extra.net")
def net(m):
    """A landing net slung across the back, its hoop above the left shoulder."""
    chest = both("Spine1", "Spine2")
    c = oval(TORSO, 1.165, pi, 0.075)
    tilt = Matrix.Rotation(radians(42), 3, "Y")
    place = lambda x, y, z: c + tilt @ Vector((x, y, z))
    m.tube([place(0, 0, z) for z in (-0.340, -0.334, -0.10, 0.20, 0.400)], [0.012, 0.0165, 0.0155, 0.0150, 0.0145], chest, "wood", sides=10, ink=FINE)
    for z in (-0.30, 0.385):
        m.tube([place(0, 0, z - 0.020), place(0, 0, z + 0.020)], [0.0185, 0.0185], chest, "metal", sides=10, ink=0.0022)
    hoop = lambda t, s=1.0, y=0.0: place(0.150 * s * sin(t), y, 0.585 - 0.180 * s * cos(t))
    rim = [hoop(t) for t in around(36)]
    m.tube([*rim, rim[0]], [0.0115] * 37, chest, "accent", sides=8, ends=(False, False), ink=FINE)
    # The bag: cords round and down, open between.
    deep = lambda f: (cos(f * 1.45), 0.170 * sin(f * 1.45))
    for f in (0.28, 0.52, 0.76):
        s, y = deep(f)
        row = [hoop(t, s, y) for t in around(24)]
        m.tube([*row, row[0]], [0.0030] * 25, chest, "lace", sides=5, ends=(False, False), ink=0.0010)
    for k in range(16):
        for spin in (-0.55, 0.55):
            cord = [hoop(k * pi / 8 + spin * f, *deep(f)) for f in (0, 0.25, 0.5, 0.75, 1.0)]
            m.tube(cord, [0.0026] * 5, chest, "lace", sides=4, ink=0)
    shoulder_strap(m, taut(oval(TORSO, 1.045, radians(-105), 0.050), 1, False), "leather", 0.0150)
    shoulder_strap(m, [Vector((0.094, 0.046, 1.484)), Vector((0.110, 0.096, 1.450)), place(0, -0.006, 0.230)], "leather", 0.0150)
    shoulder_strap(m, [oval(TORSO, 1.045, radians(-105), 0.050), oval(TORSO, 1.030, radians(-135), 0.054), place(0, -0.006, -0.200)], "leather", 0.0150)


@part("extra.airtank")
def airtank(m):
    """A yellow air bottle on the back, with its harness and a hose to the chest."""
    chest = both("Spine1", "Spine2")
    c = oval(TORSO, 1.190, pi, 0.098)
    up = lambda z, y=0.0: c + Vector((0, y, z))
    m.tube([up(z) for z in (-0.215, -0.205, -0.170, 0.130, 0.165, 0.190, 0.200)], [0.050, 0.066, 0.072, 0.072, 0.062, 0.036, 0.020], chest, "sun", sides=22, tone=[0.7, 0.85, 1, 1, 1.05, 1.1, 1])
    m.tube([up(z) for z in (-0.222, -0.216, -0.166, -0.162)], [0.060, 0.074, 0.077, 0.070], chest, "pupil", sides=22, tone=1.5, ink=FINE)
    for z in (-0.080, 0.070):
        ring(m, up(z), 0.0735, 0.0735, 0.0050, chest, "pupil", n=24, tall=0.013, ink=FINE, tone=1.5)
    m.tube([up(0.196), up(0.232)], [0.016, 0.016], chest, "metal", sides=10, ink=FINE)
    m.tube([up(0.222) + Vector((x, 0, 0)) for x in (-0.040, -0.036, -0.018, 0.018, 0.026)], [0.013, 0.016, 0.009, 0.009, 0.006], chest, "metal", sides=10, across=(0, 1, 0), ink=0.0024)
    for side, _ in SIDES:
        line = curve([up(0.090, -0.060) + Vector((side * 0.060, 0, 0)), Vector((side * 0.098, 0.060, 1.482)), oval(TORSO, 1.385, side * radians(46), 0.032), oval(TORSO, 1.270, side * radians(60), 0.034), oval(TORSO, 1.150, side * radians(96), 0.034), up(-0.120, -0.050) + Vector((side * 0.070, 0, 0))], 20)
        m.tube(line, [(0.0170, 0.0070)] * 21, [torso_weights(p) for p in line], "pupil", sides=8, ink=FINE, tone=1.6)
    ring(m, Vector((0, table(TORSO, 1.075)[2], 1.075)), table(TORSO, 1.075)[0] + 0.026, table(TORSO, 1.075)[1] + 0.026, 0.0060, torso_weights, "pupil", n=36, tall=0.015, ink=FINE, tone=1.6)
    m.box(oval(TORSO, 1.075, 0, 0.034), (0.020, 0.006, 0.017), torso_weights, "metal", ink=0.0020)
    # The breathing piece rests on the chest.
    end = oval(TORSO, 1.245, radians(16), 0.044)
    hose = curve([up(0.222) + Vector((0.026, 0, 0)), Vector((0.150, 0.110, 1.490)), Vector((0.158, -0.010, 1.440)), oval(TORSO, 1.330, radians(44), 0.050), end], 18)
    m.tube(hose, [0.0095] * 19, [torso_weights(p) for p in hose], "pupil", sides=8, ink=0.0024, tone=1.5)
    out = Vector((end.x * 0.6, -0.2, 0)).normalized()
    m.ball(end, (0.031, 0.031, 0.017), torso_weights, "band", facing(out), sides=16, rows=7, ink=FINE)
    m.ball(end + out * 0.015, (0.015, 0.015, 0.006), torso_weights, "white", facing(out), sides=10, rows=4, ink=0.0016)


def upright(side=1):
    """For something held in a fist that stands up when the forearm is raised: where a point `s` along it lies, and the hand's weights.
    `x` is out to the side and `f` on past the knuckles."""
    hold, hand_ = grip(side)
    return hold, hand_, lambda s, x=0.0, f=0.0: hold + Vector((side * x, -s, -f))


@part("extra.ladle")
def ladle(m):
    """A soup ladle nearly as long as an arm, in the left fist."""
    hold, hand_, spot = upright()
    m.tube([spot(s) for s in (-0.130, -0.124, -0.050, 0.050, 0.056)], [0.009, 0.0150, 0.0135, 0.0125, 0.009], hand_, "wood", sides=10, ink=FINE)
    m.tube([spot(-0.128), spot(-0.146)], [0.0060, 0.0060], hand_, "metal", sides=8, ink=0.0018)
    m.tube(curve([spot(0.050), spot(0.200), spot(0.310), spot(0.345, 0, 0.006)], 10), [0.0082] * 11, hand_, STEEL, sides=8, ink=0.0026, tone=0.82)
    # The bowl opens ahead.
    c = spot(0.385, 0, 0.030)
    rows = ((1.00, 0.0), (0.94, -0.026), (0.74, -0.048), (0.40, -0.060), (0.05, -0.063))
    bowl = lambda r, d: [c + Vector((0.070 * r * cos(t), 0.070 * r * sin(t), -d - 0.030)) for t in around(24)]
    m.loft([(bowl(r * 0.86, d * 0.84), hand_) for r, d in reversed(rows)] + [(bowl(r, d), hand_) for r, d in rows], STEEL, ends=(True, True), ink=FINE, tone=[0.60, 0.62, 0.66, 0.70, 0.8, 1.05, 0.95, 0.85, 0.78, 0.75])


@part("extra.pan")
def pan(m):
    """A black skillet with a fried egg in it, held out by its handle."""
    hold, hand_ = grip(1)
    start = len(m.verts)
    # Level when the forearm is: the pan faces ahead when the arm hangs, and up when it is raised.
    spot = lambda x, up, f: hold + Vector((x, -up, -f))
    m.tube([spot(0, 0, f) for f in (-0.060, -0.054, 0.040, 0.110)], [(0.010, 0.006), (0.0165, 0.0100), (0.0140, 0.0090), (0.0110, 0.0075)], hand_, "wood", sides=10, ink=FINE)
    c = 0.232
    disc = lambda r, up: ([spot(r * cos(t), up, c + r * sin(t)) for t in around(36)], hand_)
    m.loft([disc(r, up) for r, up in ((0.02, -0.016), (0.106, -0.016), (0.118, -0.008), (0.132, 0.026), (0.126, 0.027), (0.112, -0.002), (0.02, -0.004))], "pupil", ends=(True, True), tone=[1.4, 1.5, 1.7, 2.2, 2.4, 1.6, 1.8], ink=FINE)
    white = lambda r, up: ([spot(-0.012 + r * (1 + 0.13 * sin(3 * t) + 0.07 * cos(5 * t)) * cos(t), up, c + 0.006 + r * (1 + 0.13 * sin(3 * t) + 0.07 * cos(5 * t)) * sin(t)) for t in around(36)], hand_)
    m.loft([white(r, up) for r, up in ((0.072, -0.002), (0.074, 0.004), (0.060, 0.009), (0.01, 0.010))], "white", ends=(False, True), ink=0.0018, tone=[0.86, 1, 1.04, 1.05])
    m.ball(spot(-0.020, 0.010, c), (0.029, 0.016, 0.029), hand_, "sun", sides=14, rows=8, ink=0.0016)
    m.ball(spot(-0.010, 0.024, c - 0.010), (0.006, 0.003, 0.004), hand_, "glint", sides=7, rows=4, ink=0)
    # A strip of bacon, as wavy as it comes.
    strip_ = [([spot(0.062 + g * 0.012 + 0.006 * sin(i * 1.3), 0.006 + 0.005 * sin(i * 1.9) + d, c - 0.052 + 0.0125 * i) for g, d in ((-1, 0), (1, 0), (1, 0.005), (-1, 0.005))], hand_) for i in range(9)]
    m.loft(strip_, "clay", ends=(True, True), ink=0.0018, tone=[0.9 + 0.35 * (i % 2) for i in range(9)])
    bigger(m, start, hold, 1.2)


@part("extra.sausages")
def sausages(m):
    """A string of sausages worn like a scarf."""
    line = curve([oval(TORSO, 1.050, radians(24), 0.092), oval(TORSO, 1.200, radians(27), 0.070), oval(TORSO, 1.330, radians(30), 0.062), oval(TORSO, 1.405, radians(44), 0.052), Vector((0.118, 0.060, 1.482)), Vector((0.060, 0.128, 1.482)), Vector((-0.060, 0.128, 1.482)),
                  Vector((-0.118, 0.060, 1.482)), oval(TORSO, 1.405, radians(-44), 0.052), oval(TORSO, 1.330, radians(-30), 0.062), oval(TORSO, 1.170, radians(-26), 0.072)], 200)
    run = [0.0]
    for a, b in zip(line, line[1:]):
        run.append(run[-1] + (b - a).length)

    def on(s):
        k = min(max(sum(r <= s for r in run) - 1, 0), len(line) - 2)
        return line[k].lerp(line[k + 1], (s - run[k]) / max(run[k + 1] - run[k], 1e-6))
    count = 9
    long = run[-1] / count
    for i in range(count):
        path = [on((i + f) * long) for f in (0.04, 0.10, 0.22, 0.5, 0.78, 0.90, 0.96)]
        blend = torso_weights(path[3])
        m.tube(path, [0.007, 0.0250, 0.0350, 0.0375, 0.0350, 0.0250, 0.007], blend, "clay", sides=12, ink=FINE, tone=[0.75, 0.92, 1.05, 1.1, 1.05, 0.92, 0.75])
        m.ball(on((i + 1.0) * long if i < count - 1 else run[-1] * 0.999), 0.0120, blend, "lace", sides=7, rows=5, ink=0.0016)


@part("extra.gelato")
def gelato(m):
    """Three scoops in a cone, far too tall, in the left fist."""
    hold, hand_, spot = upright()
    start = len(m.verts)
    m.tube([spot(s) for s in (-0.105, -0.095, 0.060, 0.066)], [0.004, 0.009, 0.0450, 0.0460], hand_, "lace", sides=18, ink=FINE, tone=[0.8, 0.85, 1.0, 1.1])
    first = len(m.faces) - 18 * 3 - 2
    cone = Cloth(m, first)
    for spin in (-1, 1):
        for k in range(6):
            wind = [spot(s, 0.07 * cos(k * pi / 3 + spin * s * 9), 0.07 * sin(k * pi / 3 + spin * s * 9)) for s in (-0.060, -0.020, 0.020, 0.056)]
            crease(m, cone, wind, 0.0030, "wood", 0.9, 0.0014, 8, 1.0)
    for s, x, f, r, paint in ((0.092, 0, 0, 0.060, "rose"), (0.164, 0.010, 0.004, 0.054, "white"), (0.230, -0.004, -0.004, 0.047, "hemp")):
        m.ball(spot(s, x, f), (r, r * 0.92, r), hand_, paint, sides=18, rows=10, ink=FINE, tone=1.12)
        # The skirt a scoop leaves.
        for t in around(9):
            m.ball(spot(s - r * 0.55, x + r * 0.84 * cos(t), f + r * 0.84 * sin(t)), (r * 0.27, r * 0.20, r * 0.27), hand_, paint, sides=8, rows=5, ink=0.0014, tone=1.06)
    m.ball(spot(0.286, -0.004, -0.004), 0.0165, hand_, "band", sides=10, rows=7, ink=0.0024)
    m.tube(curve([spot(0.298, -0.004, -0.004), spot(0.322, 0.004, 0.002), spot(0.338, 0.016, 0.006)], 4), [0.0026] * 5, hand_, "hemp", sides=5, ink=0.0014, tone=0.7)
    m.tube([spot(0.215, 0.030, 0.014), spot(0.305, 0.062, 0.026)], [0.0100, 0.0100], hand_, "lace", sides=9, ink=0.0022, tone=0.9)
    bigger(m, start, hold, 1.35)


@part("extra.stethoscope")
def stethoscope(m):
    """Round the neck, its cup on the chest."""
    fork = oval(TORSO, 1.265, radians(-10), 0.050)
    for side, z in ((-1, 1.265), (1, 1.265)):
        line = curve([fork, oval(TORSO, 1.330, side * radians(26), 0.048), oval(TORSO, 1.400, side * radians(42), 0.046), Vector((side * 0.112, 0.054, 1.476)), Vector((side * 0.062, 0.124, 1.478)), Vector((0, 0.140, 1.474))], 18)
        m.tube(line, [0.0092] * 19, [torso_weights(p) for p in line], "accent", sides=8, ink=0.0026)
    line = curve([fork, oval(TORSO, 1.210, radians(-6), 0.052), oval(TORSO, 1.165, radians(8), 0.052), oval(TORSO, 1.185, radians(24), 0.050)], 12)
    m.tube(line, [0.0092] * 13, [torso_weights(p) for p in line], "accent", sides=8, ink=0.0026)
    m.ball(fork, (0.0135, 0.0125, 0.0165), torso_weights, "metal", sides=10, rows=6, ink=0.0020)
    cup = line[-1]
    out = Vector((cup.x * 0.9, -0.2, 0)).normalized()
    m.ball(cup, (0.033, 0.033, 0.013), torso_weights, "metal", facing(out), sides=18, rows=6, ink=FINE)
    m.ball(cup + out * 0.010, (0.022, 0.022, 0.006), torso_weights, "white", facing(out), sides=14, rows=4, ink=0.0016)


@part("extra.wrench")
def wrench(m):
    """A big spanner in the left fist."""
    hold, hand_ = grip(1)
    start = len(m.verts)
    way = Vector((0.34, -0.42, -0.84)).normalized()
    flat = Vector((0.45, -1, 0))
    flat = (flat - way * flat.dot(way)).normalized()
    wide = way.cross(flat)
    spot = lambda s, u, v=0.0: hold + way * s + wide * u + flat * v
    m.loft([([spot(s, w * bend(cos(t), 4), 0.0085 * bend(sin(t), 4)) for t in around(16)], hand_) for s, w in ((-0.155, 0.017), (-0.10, 0.0165), (0.10, 0.0165), (0.205, 0.020))], STEEL, ends=(True, True), ink=FINE, tone=0.80)
    # An open jaw at one end and a ring at the other.
    jaw_ = [(0.052, 0.62), (0.058, 0.95), (0.058, 1.5), (0.057, 2.2), (0.056, pi), (0.057, 2 * pi - 2.2), (0.058, 2 * pi - 1.5), (0.058, 2 * pi - 0.95), (0.052, 2 * pi - 0.62)]
    path = [spot(0.250 + r * cos(t) * 0.80, r * sin(t) * 0.74) for r, t in jaw_]
    m.tube(path, [(0.0125, 0.0190)] * 9, hand_, STEEL, sides=10, across=flat, ink=FINE, tone=0.84)
    eye = [spot(-0.186 + 0.034 * cos(t), 0.034 * sin(t)) for t in around(18)]
    m.tube([*eye, eye[0]], [0.0125] * 19, hand_, STEEL, sides=8, ends=(False, False), ink=FINE, tone=0.84)
    held_bigger(m, start, hold, 1.35, 1)


@part("extra.books")
def books(m):
    """Four library books in a strap, from the left hand."""
    hold, hand_ = grip(1)
    start = len(m.verts)
    c = hold + Vector((0.066, -0.004, -0.115))
    z = 0.0
    sizes = ((0.076, 0.104, 0.020, "band", 4), (0.080, 0.112, 0.029, "accent", -5), (0.070, 0.100, 0.017, "sun", 7), (0.082, 0.108, 0.025, "plum", -2))
    for x, y, tall, paint, spin in sizes:
        turned_ = Matrix.Rotation(radians(spin), 3, "Z")
        middle = c - Vector((0, 0, z + tall))
        m.box(middle, (x - 0.004, y - 0.004, tall - 0.004), hand_, "white", turned_, soft=0.1, ink=0, tone=0.94)
        for g in (-1, 1):
            m.box(middle + Vector((0, 0, g * (tall - 0.0024))), (x, y, 0.0032), hand_, paint, turned_, soft=0.3, ink=FINE)
        m.box(middle + turned_ @ Vector((x - 0.002, 0, 0)), (0.0052, y, tall), hand_, paint, turned_, soft=0.5, ink=FINE, tone=0.94)
        for g in (-0.6, 0.6):
            m.box(middle + turned_ @ Vector((x + 0.0030, g * y, 0)), (0.0022, 0.005, tall * 0.94), hand_, "metal", turned_, ink=0)
        z += 2 * tall
    loop = [c + Vector((0.089 * bend(cos(t), 9), 0.034, -z / 2 + (z / 2 + 0.006) * bend(sin(t), 9))) for t in around(40)]
    for y in (-0.034, 0.034):
        m.tube([*(p + Vector((0, y - 0.034, 0)) for p in loop), loop[0] + Vector((0, y - 0.034, 0))], [(0.011, 0.0038)] * 41, hand_, "leather", sides=8, across=(0, 1, 0), ends=(False, False), ink=0.0022)
    m.tube(curve([c + Vector((0, 0.034, 0.004)), c + Vector((-0.030, 0.034, 0.070)), hold + Vector((0, 0.020, 0.004)), hold + Vector((0, -0.020, 0.004)), c + Vector((-0.030, -0.034, 0.070)), c + Vector((0, -0.034, 0.004))], 18), [0.0075] * 19, hand_, "leather", sides=8, ink=0.0024)
    held_bigger(m, start, hold, 1.2, 1)


@part("extra.skateboard")
def skateboard(m):
    """A deck strapped across the back, wheels out."""
    chest = both("Spine1", "Spine2")
    c = oval(TORSO, 1.260, pi, 0.092)
    tilt = Matrix.Rotation(radians(38), 3, "Y")
    place = lambda x, y, z: c + tilt @ Vector((x, y, z))
    kick = lambda z: -0.050 * smooth((abs(z) - 0.235) / 0.12) ** 1.2

    first, start = len(m.faces), len(m.verts)
    # Rows from end to end, so that the deck can bend.
    rows = []
    for i in range(25):
        z = 0.340 * sin(pi * (i / 24 - 0.5))
        x = 0.095 * max(1 - (abs(z) / 0.3405) ** 5, 0.02) ** 0.5
        rows.append(([place(x, kick(z) - 0.008, z), place(x, kick(z) + 0.008, z), place(x * 0.3, kick(z) + 0.009, z), place(-x * 0.3, kick(z) + 0.009, z), place(-x, kick(z) + 0.008, z), place(-x, kick(z) - 0.008, z)], chest))
    m.loft(rows, "sky", ends=(True, True), ink=FINE)
    deck = Cloth(m, first)
    # A lightning bolt down the middle, between the wheels.
    bolt = [(0.030, 0.120), (-0.046, -0.016), (-0.006, -0.010), (-0.030, -0.120), (0.048, 0.022), (0.008, 0.016)]
    decal(m, deck, lambda x, z: place(x, 0.06, z), bolt, "sun", 1.0, 0.0030, (0.0, 0.003))
    for z in (-0.185, 0.185):
        m.box(place(0, 0.018, z), (0.030, 0.007, 0.036), chest, "metal", tilt, ink=0.0022, tone=0.9)
        m.tube([place(x, 0.040, z) for x in (-0.074, 0, 0.074)], [0.0085, 0.0150, 0.0085], chest, "metal", sides=9, across=(0, 1, 0), ink=0.0024, tone=0.85)
        for g in (-1, 1):
            m.tube([place(g * x, 0.044, z) for x in (0.058, 0.062, 0.086, 0.090)], [0.025, 0.030, 0.030, 0.024], chest, "band", sides=16, across=(0, 1, 0), ink=FINE)
            m.ball(place(g * 0.090, 0.044, z), (0.004, 0.011, 0.011), chest, "metal", tilt, sides=9, rows=5, ink=0.0014)
    bigger(m, start, c, 1.3)
    shoulder_strap(m, taut(oval(TORSO, 1.045, radians(-105), 0.050), 1, False), "pupil", 0.0150, tone=1.6)
    shoulder_strap(m, [Vector((0.094, 0.046, 1.484)), Vector((0.106, 0.092, 1.450)), place(0.0, -0.010, 0.200)], "pupil", 0.0150, tone=1.6)
    shoulder_strap(m, [oval(TORSO, 1.045, radians(-105), 0.050), oval(TORSO, 1.045, radians(-135), 0.050), place(0, -0.010, -0.180)], "pupil", 0.0150, tone=1.6)


@part("extra.binoculars")
def binoculars(m):
    """Field glasses on a strap, resting on the chest."""
    chest = only("Spine2")
    c = oval(TORSO, 1.205, 0, 0.075)
    for side, _ in SIDES:
        up = lambda z: c + Vector((side * (0.036 + 0.05 * max(-z, 0)), -0.03 * max(-z, 0), z))
        m.tube([up(z) for z in (0.062, 0.060, 0.044, 0.034, 0.010, -0.020, -0.052, -0.066, -0.068)], [0.016, 0.0215, 0.0215, 0.0185, 0.0250, 0.0270, 0.0330, 0.0335, 0.0270], chest, "pupil", sides=16, ink=FINE, tone=1.7)
        ring(m, up(-0.050), 0.0335, 0.0335, 0.0030, chest, "metal", n=18, ink=0.0012)
        ring(m, up(0.040), 0.0205, 0.0205, 0.0028, chest, "metal", n=16, ink=0.0012)
        m.ball(up(-0.067), (0.026, 0.026, 0.004), chest, "sky", sides=14, rows=4, ink=0)
        line = curve([up(0.030) + Vector((side * 0.024, 0, 0)), oval(TORSO, 1.330, side * radians(26), 0.046), oval(TORSO, 1.400, side * radians(42), 0.044), Vector((side * 0.110, 0.054, 1.474)), Vector((side * 0.060, 0.120, 1.476)), Vector((0, 0.134, 1.472))], 18)
        m.tube(line, [(0.0100, 0.0044)] * 19, [torso_weights(p) for p in line], "leather", sides=8, ink=0.0022)
    m.box(c + Vector((0, 0, 0.004)), (0.018, 0.012, 0.024), chest, "pupil", ink=0.0022, tone=1.5)
    m.tube([c + Vector((0, -0.004, z)) for z in (0.026, 0.046)], [0.0100, 0.0100], chest, "metal", sides=10, ink=0.0020)


@part("extra.palette")
def palette_(m):
    """A painter's board with its dabs, held level, and two brushes through the thumb hole."""
    hold, hand_ = grip(1)
    spot = lambda x, up, f: hold + Vector((x, -up, -f))
    middle = (0.075, 0.075)
    edge = lambda t: (1 + 0.10 * cos(2 * t + 0.6) - 0.30 * max(cos(t - 3.9), 0) ** 6)
    row = lambda s, up: ([spot(middle[0] + 0.150 * s * edge(t) * cos(t), up, middle[1] + 0.112 * s * edge(t) * sin(t)) for t in around(44)], hand_)
    m.loft([row(s, up) for s, up in ((0.10, 0.018), (0.98, 0.018), (1.0, 0.024), (0.98, 0.031), (0.10, 0.031))], "wood", ends=(True, True), ink=FINE, tone=[0.8, 0.86, 0.95, 1.18, 1.18])
    for k, paint in enumerate(("band", "sun", "hemp", "sky", "plum", "white", "rose")):
        t = -1.15 + 0.52 * k
        x, f = middle[0] + 0.112 * cos(t), middle[1] + 0.078 * sin(t)
        m.ball(spot(x, 0.032, f), (0.0185, 0.0085, 0.0160), hand_, paint, sides=11, rows=6, ink=0.0016)
        m.ball(spot(x + 0.006, 0.037, f + 0.004), (0.0100, 0.0070, 0.0085), hand_, paint, sides=8, rows=5, ink=0, tone=1.15)
    for x, lean, paint in ((-0.010, -0.16, "band"), (0.012, 0.10, "sky")):
        way = Vector((lean, -1, -0.10)).normalized()
        at_ = lambda s: spot(x, 0, 0) + way * s
        m.tube([at_(s) for s in (-0.060, -0.055, 0.060, 0.145)], [0.0030, 0.0055, 0.0068, 0.0048], hand_, "lace", sides=7, ink=0.0020)
        m.tube([at_(0.143), at_(0.172)], [0.0066, 0.0076], hand_, "metal", sides=8, ink=0.0018)
        m.tube([at_(s) for s in (0.170, 0.184, 0.206, 0.216)], [0.0078, 0.0115, 0.0080, 0.0015], hand_, paint, sides=8, ink=0.0020)


@part("extra.butcher")
def butcher(m):
    """A long striped apron, plain at the hem, tied in front."""
    chest = lambda z, a, g: oval(TORSO, z, a, 0.034 + g + over_belt(z))
    lap = lambda z, a, g: pleat(z, a, 0.032 + g, 5)
    waist = both("Hips", "Spine", .3)
    cloths = []
    first = len(m.faces)
    slab(m, lambda u, v, g: chest(mix(1.035, 1.345, v), radians(mix(-1, 1, u) * mix(50, 30, v)), g), 14, 8, "accent", torso_weights, 0.009)
    cloths.append(Cloth(m, first))
    first = len(m.faces)
    slab(m, lambda u, v, g: lap(mix(0.620, 1.045, v), radians(mix(-74, 74, u)), g), 40, 9, "accent", hang, 0.009, tone=pleat_tone(5))
    cloths.append(Cloth(m, first))
    for a in range(-60, 61, 15):
        crease(m, cloths[1], [lap(z, radians(a), 0.05) for z in (1.020, 0.90, 0.78, 0.628)], 0.0085, "white", 1.0, 0.0022, 12, 1.0)
        top = 1.335 if abs(a) < 28 else 1.335 - 0.0105 * (abs(a) - 28)
        if abs(a) < 48:
            crease(m, cloths[0], [chest(z, radians(a), 0.05) for z in (1.060, (1.06 + top) / 2, top)], 0.0085, "white", 1.0, 0.0022, 8, 1.0)
    m.loft([([oval(SKIRT, 1.040 + dz, a, g) for a in around(36)], waist) for dz, g in ((-0.014, 0.026), (-0.012, 0.044), (0.012, 0.046), (0.014, 0.030))], "white", ink=FINE, tone=0.94)
    knot = oval(SKIRT, 1.040, radians(14), 0.054)
    m.ball(knot, (0.014, 0.011, 0.012), waist, "white", ink=0.0024)
    for x, z in ((-0.030, -0.085), (0.026, -0.105)):
        m.tube(curve([knot, knot + Vector((x * 0.6, -0.014, z * 0.45)), knot + Vector((x, -0.010, z))], 6), [(0.0085, 0.0040)] * 7, hang, "white", sides=7, ink=0.0022)
    for side, _ in SIDES:
        line = curve([chest(1.335, side * radians(27), 0.002), oval(TORSO, 1.400, side * radians(36), 0.040), Vector((side * 0.088, 0.050, 1.478)), Vector((side * 0.050, 0.120, 1.478)), Vector((0, 0.134, 1.474))], 16)
        m.tube(line, [(0.0125, 0.0050)] * 17, [torso_weights(p) for p in line], "white", sides=8, tone=0.94, ink=0.0026)


# --- football ---------------------------------------------------------------------------------

# The strokes of a shirt number, in a box as high as one and standing on zero.
STROKES = {"0": [[(0.27 * sin(t), 0.5 + 0.5 * cos(t)) for t in (2 * pi * k / 12 for k in range(13))]],
           "1": [[(0.04, 0.0), (0.04, 0.5), (0.04, 1.0)], [(0.02, 0.98), (-0.10, 0.88), (-0.20, 0.80)]],
           "4": [[(0.10, 0.0), (0.10, 0.5), (0.10, 1.0)], [(0.08, 0.98), (-0.12, 0.64), (-0.30, 0.30)], [(-0.30, 0.28), (0.0, 0.28), (0.29, 0.28)]],
           "5": [[(0.25, 1.0), (0.0, 1.0), (-0.24, 1.0)], [(-0.24, 0.98), (-0.25, 0.76), (-0.27, 0.55)],
                 [(-0.27, 0.53), (-0.05, 0.63), (0.17, 0.57), (0.28, 0.34), (0.18, 0.09), (-0.04, 0.0), (-0.28, 0.08)]],
           "7": [[(-0.29, 1.0), (0.0, 1.0), (0.29, 1.0)], [(0.27, 1.0), (0.08, 0.52), (-0.10, 0.0)]],
           "2": [[(-0.27, 0.76), (-0.18, 0.95), (0.02, 1.0), (0.22, 0.92), (0.26, 0.70), (0.10, 0.42), (-0.12, 0.20), (-0.28, 0.0)], [(-0.28, 0.0), (0.0, 0.0), (0.28, 0.0)]],
           "3": [[(-0.25, 0.86), (-0.10, 0.99), (0.12, 0.98), (0.24, 0.80), (0.16, 0.60), (-0.06, 0.54)], [(-0.06, 0.54), (0.18, 0.48), (0.28, 0.26), (0.16, 0.05), (-0.08, 0.0), (-0.28, 0.12)]],
           "6": [[(0.20, 0.97), (0.0, 0.94), (-0.18, 0.72), (-0.27, 0.40), (-0.24, 0.16)], [(0.27 * sin(t), 0.29 + 0.29 * cos(t)) for t in (2 * pi * k / 12 for k in range(13))]],
           "8": [[(0.23 * sin(t), 0.76 + 0.24 * cos(t)) for t in (2 * pi * k / 12 for k in range(13))], [(0.28 * sin(t), 0.27 + 0.27 * cos(t)) for t in (2 * pi * k / 12 for k in range(13))]],
           "9": [[(0.27 * sin(t), 0.71 + 0.29 * cos(t)) for t in (2 * pi * k / 12 for k in range(13))], [(0.24, 0.84), (0.27, 0.60), (0.18, 0.28), (0.0, 0.06), (-0.20, 0.03)]]}


def numbered(m, cloth, number, place, tall, paint="trim", lift=0.0030):
    """A number printed on a shirt, its foot at `place(0, 0)`."""
    # A one is narrow, and stands nearer to what follows it.
    left = {"10": (-0.31, 0.22), "11": (-0.13, 0.27)}.get(number, (0.0,))
    for x, digit in zip(left, number):
        for line in STROKES[digit]:
            crease(m, cloth, [place(tall * (x + u), tall * v) for u, v in line], tall * 0.088, paint, 1.0, lift, 14, 1.0)


def football_shirt(m, cloth, number, upto):
    """What makes a top into a football shirt: a collar, a stripe down each shoulder and a number on both sides."""
    rumple(m, cloth, "top", upto)
    armhole_seam(m, cloth, "top")
    for side, _ in SIDES:
        crease(m, cloth, [on_arm(side, s, 92) for s in (0.75, 1.4, 2.1, upto - 1.05)], 0.0125, "trim", 1.0, 0.0024, 16, 1.0)
    collar(m, "trim", 1.0, thread=None)
    numbered(m, cloth, number, on_chest(180, 1.135), 0.205 if len(number) == 1 else 0.180)
    numbered(m, cloth, number, on_chest(0, 1.150), 0.125)


def outfield(m, number, pattern=None):
    """Short sleeves, worn loose over the shorts."""
    first = len(m.faces)
    cloth = bodice(m, "top", 4, 0.019, grow=0.018, low=0.968, flare=0.020, over=True)
    if pattern:
        torso = lambda p: abs(p.x) < 0.17
        if pattern == "vertical":
            for x in (-0.14, -0.07, 0.0, 0.07, 0.14):
                m.cut(first, (x, 0, 0), (1, 0, 0), torso)
        else:
            for z in (1.180, 1.215, 1.250):
                m.cut(first, (0, 0, z), (0, 0, 1), torso)
        for n in range(first, len(m.faces)):
            center = sum((m.verts[i] for i in m.faces[n]), Vector()) / len(m.faces[n])
            if not torso(center):
                continue
            if pattern == "vertical" and int((center.x + 0.21) / 0.07) % 2 == 0:
                m.paints[n] = "band"
            elif pattern == "chest" and 1.180 < center.z < 1.250:
                m.paints[n] = "band" if center.z < 1.215 else "white"
        cloth = Cloth(m, first)
    football_shirt(m, cloth, number, 4)
    for a in (0, 90, 180, 270):
        crease(m, cloth, [oval(TORSO, 0.985, radians(a + b), 0.08) for b in (0, 30, 60, 91)], 0.0018, "top", 0.70, 0.0014, 8, 1.0)
    for side, _ in SIDES:
        cuff(m, side, 4, 0.031, 0.013, "trim", 0.007)


@part("top.kit10")
def kit10(m):
    outfield(m, "10")


@part("top.kitfrance")
def kit_france(m):
    outfield(m, "10", "chest")


@part("top.kitargentina")
def kit_argentina(m):
    outfield(m, "10", "vertical")


@part("top.kit7")
def kit7(m):
    outfield(m, "7")


@part("top.kit4")
def kit4(m):
    outfield(m, "4")


@part("top.kit5")
def kit5(m):
    outfield(m, "5")


@part("top.keeper")
def keeper_top(m):
    """Tucked in, with long sleeves, padded at the elbows."""
    cloth = bodice(m, "top", 4, 0.021, grow=0.014, low=1.012, puff=0.012, flare=0.010)
    football_shirt(m, cloth, "1", 4)
    for side, _ in SIDES:
        # From here down each sleeve is a piece of its own: melted into the body it would drag the shirt about with it.
        # Melted alone, though, so it bends at the elbow exactly as the arm in it does.
        _, path, radii, weights = limb(side)
        shape = Mesh()
        shape.tube(path[2:9], [r + g for r, g in zip(radii[2:9], (0.014, 0.014, 0.018, 0.022, 0.020, 0.016, 0.014))], weights[2:9], "top", sides=16)
        sleeve = m.fuse(shape, "top", rounds=4, faces=560)
        cuff(m, side, 4, 0.024, 0.006, "top", 0.006, 0.90)
        crease(m, sleeve, [on_arm(side, s, 92) for s in (3.2, 4.4, 5.6, 6.8, 7.8)], 0.0125, "trim", 1.0, 0.0024, 14, 1.0)
        patch(m, sleeve, lambda u, v: on_arm(side, 5.0 + 0.62 * v, 180 + 34 * u * (1 - 0.25 * v * v)), "trim", 0.90, 0.0050, 5, 6, 0.0022)
        ribs(m, side, 9, 0.014, 0.018, "trim", 0.009)


@part("bottom.kit")
def kit_shorts(m):
    """Loose football shorts, cut above the knee, striped down the side."""
    cloth = hips_and_legs(m, [(0.930, .096), (0.860, .102), (0.760, .107), (0.690, .111), (0.655, .112)], 1900)
    leg_creases(m, cloth, 0.65)
    bare_legs(m, 0.73)
    # Elastic at the waist.
    waist = both("Hips", "Spine", .3)
    m.loft([([oval(HIPS, z, a, 0.010 + g) for a in around(30)], waist) for z, g in ((1.008, 0), (1.010, 0.008), (1.046, 0.008), (1.048, 0))], "bottom", tone=0.90, ink=FINE)
    for side, _ in SIDES:
        crease(m, cloth, [on_leg(side, z, 92, 0.16) for z in (0.955, 0.860, 0.760, 0.662)], 0.0150, "trim", 1.0, 0.0024, 14, 1.0)
        turn_up(m, side, 0.659, 0.109, 0.009, 1.0, "trim", 0.0045)


@part("shoes.cleats")
def cleats(m):
    """Low boots on studs, under long hooped socks."""
    for side, _ in SIDES:
        name, middle, across, out, weigh, skin = shoe(m, side, 0.032, 0.97, "shoes", heel_=0, rand="sole", thread=None, low=0.015)
        for f, w in ((0.10, 0.034), (0.60, 0.050), (0.86, 0.042)):
            for g in (-1, 1):
                p = middle(f) + across * (g * w)
                m.tube([p + Vector((0, 0, z)) for z in (0.018, 0.001)], [0.0125, 0.0085], weigh, "sole", sides=7, tone=0.72, ink=0.0020)
        # A broad stripe down both sides, from the laces to the sole.
        for g in (0, 180):
            tilt = 1 if g == 0 else -1
            crease(m, skin, [over_foot(middle, across, f, g + tilt * a) for f, a in ((0.50, 52), (0.43, 26), (0.38, 2))], 0.0130, "sole", 1.0, 0.0022, 8, 1.0)
        laces(m, skin, middle, across, weigh, ((0.38, 20), (0.47, 21), (0.56, 21), (0.64, 20)), "white", bow=False)
        # The sock, shaped to the calf, folded over under the knee.
        shin = leg_weights(*leg(side))
        first = len(m.faces)
        calf = ((0.075, .049), (0.120, .050), (0.180, .052), (0.250, .057), (0.320, .063), (0.390, .066), (0.440, .066), (0.472, .064))
        m.tube([down_leg(side, z) for z, _ in calf], [r for _, r in calf], [shin(Vector((0, 0, z))) for z, _ in calf], "top", sides=20)
        knit = Cloth(m, first)
        for z, a, b in ((0.150, -50, 40), (0.172, 40, -40), (0.215, 130, 215)):
            crease(m, knit, [on_leg(side, z, a), on_leg(side, z - 0.012, (a + b) / 2), on_leg(side, z, b)], 0.0042, "top", 0.78)
        ring(m, down_leg(side, 0.452), 0.0665, 0.0665, 0.0050, shin, "trim", n=24, tall=0.026)
        ring(m, down_leg(side, 0.394), 0.0660, 0.0660, 0.0024, shin, "trim", n=24, tall=0.009, ink=0)


@part("extra.keepers")
def keeper_gloves(m):
    """A keeper's gloves: big soft palms, a coloured back and a broad strap round the wrist."""
    for side, _ in SIDES:
        name, path, radii, weights = limb(side)
        shape = Mesh()
        hand(shape, side, 0.0125)
        hide = m.fuse(shape, "accent", voxel=0.0062, rounds=3, faces=900)
        wrist, knuckle = at(name + "Hand"), at(name + "HandMiddle1")
        away = Vector((side, 0, 0))
        spread = (at(name + "HandIndex1") - at(name + "HandPinky1")).normalized()
        patch(m, hide, lambda u, v: wrist.lerp(knuckle, 0.56 + 0.44 * v) + spread * (u * 0.034) + away * 0.09, "band", 1.0, 0.0040, 5, 5, 0.0022)
        for finger in ("Index", "Middle", "Ring", "Pinky"):
            a, b = at(f"{name}Hand{finger}1"), at(f"{name}Hand{finger}3")
            crease(m, hide, [a.lerp(b, f) + away * 0.07 for f in (0.0, 0.5, 1.0)], 0.0088, "band", 1.0, 0.0024, 6, 0.8)
        way = facing(path[9] - path[8])
        r = radii[8] + 0.013
        m.loft([([path[8] + way @ Vector(((r + g) * cos(a), (r + g) * sin(a), z)) for a in around(20)], weights[9]) for z, g in ((0.068, -0.012), (0.068, 0.001), (0.044, 0.003), (0.014, 0.004), (0.006, 0.003), (0.006, -0.010))],
               "band", tone=[0.6, 1.0, 1.0, 1.0, 0.9, 0.5], ink=FINE)


# --- the clubs' shirts --------------------------------------------------------------------------

# Every club shirt has the one cut, so that any number and any crest lies on any of them. A club in cast.json names
# its shirt and crest, a player their number. The shirt is `top` and the pattern in it `accent`.

def club_cloth(m):
    return bodice(m, "top", 4, 0.019, grow=0.018, low=0.968, flare=0.020, over=True)


_club_cloth = []


def on_shirt():
    """The bare cloth of a club shirt, to lay a print on that is a part of its own."""
    if not _club_cloth:
        _club_cloth.append(club_cloth(Mesh()))
    return _club_cloth[0]


# Where the front of a shirt ends and the back begins, and how far out the sleeves are set in.
SEAM, SLEEVE = 0.036, 0.172


def behind_number(p):
    """The plain square on the back that a number stands on."""
    return p.y > SEAM and abs(p.x) < 0.1125 and 1.100 < p.z < 1.375


def club_shirt(m, cuts=(), dyed=lambda p: False):
    """A football shirt slit along the planes `cuts`, with the pattern's colour wherever `dyed(middle)` holds."""
    cloth = club_cloth(m)
    rumple(m, cloth, "top", 4)
    armhole_seam(m, cloth, "top")
    for a in (0, 90, 180, 270):
        crease(m, cloth, [oval(TORSO, 0.985, radians(a + b), 0.08) for b in (0, 30, 60, 91)], 0.0018, "top", 0.70, 0.0014, 8, 1.0)
    for point, normal in cuts:
        m.cut(0, point, normal, lambda p: True)
    for i, face in enumerate(m.faces):
        if dyed(sum((m.verts[k] for k in face), Vector()) / len(face)):
            m.paints[i] = "accent"
    collar(m, "trim", 1.0, thread=None)
    for side, _ in SIDES:
        cuff(m, side, 4, 0.031, 0.013, "trim", 0.007)


BACKING = [((x, 0, 0), (1, 0, 0)) for x in (-0.1125, 0.1125)] + [((0, 0, z), (0, 0, 1)) for z in (1.100, 1.375)] + [((0, SEAM, 0), (0, 1, 0))]


@part("top.clubplain")
def club_plain(m):
    club_shirt(m)


@part("top.clubchevron")
def club_chevron(m):
    """A broad flame of a V across the chest, a thin one under it."""
    steep = 0.62
    rows = ((1.150, 1.212), (1.112, 1.130))
    cuts = [((0, 0, z), Vector((-side * steep, 0, 1)).normalized()) for side, _ in SIDES for row in rows for z in row]
    club_shirt(m, [*cuts, ((0, 0, 0), (1, 0, 0)), ((0, SEAM, 0), (0, 1, 0)), *(((side * SLEEVE, 0, 0), (1, 0, 0)) for side, _ in SIDES)],
               lambda p: p.y < SEAM and abs(p.x) < SLEEVE and any(low < p.z - steep * abs(p.x) < high for low, high in rows))


@part("top.clubstripes")
def club_stripes(m):
    """Upright stripes, with plain sleeves."""
    wide = 0.045
    edges = [wide * (k + 0.5) for k in range(-4, 4)]
    club_shirt(m, [*(((x, 0, 0), (1, 0, 0)) for x in edges), *BACKING],
               lambda p: abs(p.x) < 3.5 * wide and round(p.x / wide) % 2 == 1 and not behind_number(p))


@part("top.clubhoops")
def club_hoops(m):
    """Hoops round the body and one round each sleeve."""
    tall, foot = 0.064, 0.920
    ring_ = (0.232, 0.276)
    club_shirt(m, [*(((0, 0, foot + tall * k), (0, 0, 1)) for k in range(1, 9)), *(((side * x, 0, 0), (1, 0, 0)) for side, _ in SIDES for x in (SLEEVE, *ring_)), *BACKING],
               lambda p: ring_[0] < abs(p.x) < ring_[1] or abs(p.x) < SLEEVE and p.z < 1.432 and int((p.z - foot) / tall) % 2 == 1 and not behind_number(p))


@part("top.clubhalves")
def club_halves(m):
    """One side in each colour, sleeves and all."""
    club_shirt(m, [((0, 0, 0), (1, 0, 0)), *BACKING], lambda p: p.x > 0 and not behind_number(p))


@part("top.clubsash")
def club_sash(m):
    """A sash from the right shoulder to the left hip."""
    way = Vector((0.80, 0, 1)).normalized()
    middle = Vector((0, 0, 1.200))
    club_shirt(m, [*((middle + way * d, way) for d in (-0.043, 0.043)), ((0, SEAM, 0), (0, 1, 0)), *(((side * SLEEVE, 0, 0), (1, 0, 0)) for side, _ in SIDES)],
               lambda p: p.y < SEAM and abs(p.x) < SLEEVE and abs((p - middle).dot(way)) < 0.043)


def add_number(number):
    @part("number." + number)
    def print_(m):
        numbered(m, on_shirt(), number, on_chest(180, 1.135), 0.205 if len(number) == 1 else 0.180, "trim", 0.0046)


for _number in range(1, 12):
    add_number(str(_number))


# What each club has on its shield, round the middle of it and in halves of its width.
SHIELD = [(-1, 1.05), (0, 1.20), (1, 1.05), (0.96, 0.10), (0.62, -0.66), (0, -1.15), (-0.62, -0.66), (-0.96, 0.10)]
EMBLEMS = {
    "flame": [[(0, 0.86), (0.22, 0.42), (0.40, 0.48), (0.52, 0.02), (0.36, -0.50), (0, -0.72), (-0.36, -0.50), (-0.52, 0.0), (-0.30, 0.22), (-0.16, 0.10), (-0.18, 0.48)]],
    "tower": [[(-0.46, 0.72), (-0.24, 0.72), (-0.24, 0.50), (-0.11, 0.50), (-0.11, 0.72), (0.11, 0.72), (0.11, 0.50), (0.24, 0.50), (0.24, 0.72), (0.46, 0.72), (0.40, 0.20), (0.42, -0.60), (-0.42, -0.60), (-0.40, 0.20)]],
    "anchor": [[(-0.09, 0.78), (0.09, 0.78), (0.09, -0.66), (-0.09, -0.66)], [(-0.36, 0.44), (0.36, 0.44), (0.36, 0.28), (-0.36, 0.28)],
               [(-0.62, -0.06), (-0.40, -0.20), (0, -0.52), (0.40, -0.20), (0.62, -0.06), (0.44, -0.54), (0, -0.82), (-0.44, -0.54)]],
    "cog": [[(r * sin(t), 0.02 + r * cos(t)) for k, t in enumerate(around(32)) for r in (0.64 if k // 2 % 2 else 0.46,)]],
    "peak": [[(-0.70, -0.44), (-0.26, 0.36), (-0.08, 0.14), (0.20, 0.72), (0.70, -0.44)]],
}


def add_crest(name):
    @part("crest." + name)
    def crest(m):
        """A small shield over the heart."""
        cloth, size = on_shirt(), 0.030
        place = on_chest(27, 1.300)
        to = lambda line, grow=1.0: [(size * grow * x, size * grow * y) for x, y in line]
        decal(m, cloth, place, to(SHIELD, 1.16), "trim", 0.62, 0.0044, (0, 0))
        decal(m, cloth, place, to(SHIELD), "trim", 1.0, 0.0056, (0, 0))
        for shape in EMBLEMS[name]:
            decal(m, cloth, place, to(shape), "top", 0.92, 0.0068)
        if name == "cog":
            decal(m, cloth, place, to([(0.2 * x, 0.02 + 0.2 * y) for x, y in disc(1, 14)]), "trim", 1.0, 0.0080)


for _name in EMBLEMS:
    add_crest(_name)


@part("hat.sweatband")
def sweatband(m):
    """Towelling, low on the brow; it goes with any hair."""
    line = lambda a: mix(25, -4, smooth(turn(a) / pi))
    m.loft([([hair_at(degrees(a), line(a), 0.058 + g) + Vector((0, 0, dz)) for a in around(64)], H) for dz, g in ((-0.026, -0.012), (-0.024, 0.008), (-0.012, 0.013), (0.012, 0.013), (0.024, 0.008), (0.026, -0.012))],
           "band", ink=FINE, tone=[0.7, 0.92, 1.0, 1.05, 1.0, 0.8])


@part("extra.armband")
def armband(m):
    """The captain's, on the left arm."""
    cloth = on_shirt()
    ring_ = [[cloth.on(on_arm(1, s, a), lift) for a in range(0, 360, 20)] for s, lift in ((2.10, -0.004), (2.10, 0.0125), (2.27, 0.0135), (2.44, 0.0135), (2.62, 0.0125), (2.62, -0.004))]
    base = [p for row in ring_ for p, _, _ in row]
    m.add(base, [(r * 18 + k, r * 18 + (k + 1) % 18, (r + 1) * 18 + (k + 1) % 18, (r + 1) * 18 + k) for r in range(5) for k in range(18)],
          [w for row in ring_ for _, _, w in row], "band", 1.0, FINE)


@part("extra.wristbands")
def wristbands(m):
    for side, _ in SIDES:
        ribs(m, side, 9, 0.004, 0.024, "band", 0.009)


@part("extra.medal")
def medal(m):
    """A winner's medal on a ribbon."""
    line = strand(m, 1.262, 30, 0.046)
    line = [*line, line[0]]
    m.tube(line, [(0.0110, 0.0030)] * len(line), [torso_weights(p) for p in line], "band", sides=6, ends=(False, False), ink=0.0018)
    c, chest = oval(TORSO, 1.222, 0, 0.056), only("Spine2")
    m.ball(c, (0.036, 0.036, 0.009), chest, "metal", facing(Vector((0, -1, 0))), sides=20, rows=6, ink=FINE)
    m.ball(c + Vector((0, -0.007, 0)), (0.022, 0.022, 0.006), chest, "metal", facing(Vector((0, -1, 0))), sides=16, rows=5, tone=0.80, ink=0)


@part("extra.football")
def ball_in_hand(m):
    """A match ball balanced on the left fist, for the `carry` stance."""
    hold, hand_, spot = upright()
    r = 0.122
    c = spot(0.036 + r)
    m.ball(c, r, hand_, "white", sides=26, rows=16, ink=FINE)
    first = 0
    skin = Cloth(m, first)
    # The twelve black panels of the old ball, and the seams that run out from their corners.
    g = (1 + 5 ** 0.5) / 2
    tips = [Vector(v).normalized() for v in ((0, 1, g), (0, -1, g), (0, 1, -g), (0, -1, -g), (1, g, 0), (-1, g, 0), (1, -g, 0), (-1, -g, 0), (g, 0, 1), (-g, 0, 1), (g, 0, -1), (-g, 0, -1))]
    tilt = Matrix.Rotation(0.35, 3, "X") @ Matrix.Rotation(0.3, 3, "Z")
    for tip in tips:
        near = sorted((t for t in tips if t is not tip), key=lambda t: -t.dot(tip))[:5]
        u = (near[0] - tip * near[0].dot(tip)).normalized()
        v = tip.cross(u)
        near.sort(key=lambda t: atan2(t.dot(v), t.dot(u)))
        corner = [tip.lerp(near[k] + near[(k + 1) % 5], 0.205).normalized() for k in range(5)]
        rows = [[c + tilt @ tip.lerp(p, f).normalized() * (r + 0.0016) for q in range(5) for h in (0, 0.5) for p in (corner[q].lerp(corner[(q + 1) % 5], h),)] for f in (0.5, 1.0)]
        m.add([c + tilt @ tip * (r + 0.0016), *rows[0], *rows[1]],
              [(0, 1 + k, 1 + (k + 1) % 10) for k in range(10)] + [(1 + k, 11 + k, 11 + (k + 1) % 10, 1 + (k + 1) % 10) for k in range(10)], hand_, "pupil", 1.0, 0)
        for k in range(5):
            far = (tip + near[k] + near[(k + 1) % 5]).normalized()
            crease(m, skin, [c + tilt @ corner[k].lerp(far, f).normalized() * (r + 0.01) for f in (0, 0.5, 1)], 0.0022, "white", 0.55, 0.0014, 4, 1.0)


# --- assembly ---------------------------------------------------------------------------------

def rgb(code):
    return [int(code[i:i + 2], 16) / 255 for i in (1, 3, 5)]


def linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


FIXED = {"white": "#fbf5ec", "pupil": "#1a1013", "glint": "#fffdf6", "frame": "#8a6a3a", "ink": "#2a1a1c", "liner": "#33201d",
         "mouth": "#7a2f2e", "tongue": "#e0796c", "metal": "#d8a748", "hemp": "#5f9b45", "bud": "#a3bf68", "wood": "#a8733f", "clay": "#b9653f", "glass": "#dcebe2", "flame": "#ffd889", "rose": "#d9607a", "sun": "#efb23a", "sky": "#58a6bd", "plum": "#7a568f", "leather": "#6b3d28", "lace": "#d9b27c"}
SHINY = ("eyes", "pupil", "glint", "metal")


def palette(colors):
    return {**FIXED, **CAST["colors"], **colors}


def material(name, code):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    # Only the ink hides its near side: that is what makes it an outline.
    made.use_backface_culling = name == "ink"
    nodes, links = made.node_tree.nodes, made.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = 0.4 if name in SHINY else 1.0 if name == "ink" else 0.86
    shader.inputs["Specular IOR Level"].default_value = 0.0 if name == "ink" else 0.2
    color = (*[linear(c) for c in rgb(code)], 1)
    shader.inputs["Base Color"].default_value = color
    # The painted shading in the vertices, multiplied over the flat colour.
    paint = nodes.new("ShaderNodeVertexColor")
    paint.name = "paint"
    paint.layer_name = "Color"
    blend = nodes.new("ShaderNodeMix")
    blend.name = "blend"
    blend.data_type, blend.blend_type = "RGBA", "MULTIPLY"
    blend.inputs["Factor"].default_value = 1.0
    links.new(paint.outputs["Color"], blend.inputs["A"])
    blend.inputs["B"].default_value = color
    links.new(blend.outputs["Result"], shader.inputs["Base Color"])
    if name in ("hair", "blush"):
        # A picture goes in before the colour, which keeps the colour a plain factor the game can change.
        sheen, over_ = nodes.new("ShaderNodeTexImage"), nodes.new("ShaderNodeMix")
        sheen.image = bpy.data.images.load(str(SHINE if name == "hair" else GLOW), check_existing=True)
        sheen.name = "sheen"
        over_.data_type, over_.blend_type = "RGBA", "MULTIPLY"
        over_.inputs["Factor"].default_value = 1.0
        links.new(paint.outputs["Color"], over_.inputs["A"])
        links.new(sheen.outputs["Color"], over_.inputs["B"])
        links.new(over_.outputs["Result"], blend.inputs["A"])
        if name == "blush":
            links.new(sheen.outputs["Alpha"], shader.inputs["Alpha"])
    return made


def outward(data):
    """Turns every separate piece of the mesh right side out, open sheets included."""
    fix = bmesh.new()
    fix.from_mesh(data)
    bmesh.ops.recalc_face_normals(fix, faces=fix.faces)
    fix.faces.ensure_lookup_table()
    seen, wrong = set(), []
    for seed in fix.faces:
        if seed.index in seen:
            continue
        piece, queue = [], [seed]
        seen.add(seed.index)
        while queue:
            face = queue.pop()
            piece.append(face)
            for edge in face.edges:
                for other in edge.link_faces:
                    if other.index not in seen:
                        seen.add(other.index)
                        queue.append(other)
        middle = sum((f.calc_center_median() for f in piece), Vector()) / len(piece)
        if sum(f.normal.dot(f.calc_center_median() - middle) * f.calc_area() for f in piece) < 0:
            wrong += piece
    if wrong:
        bmesh.ops.reverse_faces(fix, faces=wrong)
    fix.to_mesh(data)
    fix.free()


def rounded(name, point, normal):
    """The way the light should see hair and faces: as one soft round form, not every lock and bump."""
    ball = point - Vector((0, 0.07, 1.70))
    ball = Vector((ball.x / 0.25, ball.y / 0.25, ball.z / 0.27)).normalized()
    if name[5:] in WHISKERS:
        # Centred on the jaw and tipped to the front, or all that faces down would lie in shadow.
        ball = Vector((point.x / 0.25, (point.y - 0.07) / 0.25, (point.z - 1.52) / 0.55)).normalized()
        return (ball * 0.68 + normal * 0.32 + Vector((0, 0, 0.16))).normalized()
    if name.startswith("hair."):
        return (ball * 0.72 + normal * 0.28).normalized()
    if point.y < 0.06:
        ball = (ball * 0.55 + Vector((0, -0.6, 0.07))).normalized()
    return (ball * 0.92 + normal * 0.08).normalized()


def outline(mesh, faces, normals, keep):
    """The ink: the same skin pushed out and turned inside out, with fewer faces, since only its edge is ever seen.
    Gives its points, faces and weights."""
    twin, points, skins = {}, [], []
    for i, ink in enumerate(mesh.inks):
        if ink > 0:
            twin[i] = len(points)
            points.append(mesh.verts[i] + normals[i] * ink)
            skins.append(mesh.weights[i])
    # The lining of a skirt gets none: nobody sees its edge, and as the legs move its ink would show through the cloth.
    solid = BVHTree.FromPolygons(mesh.verts, faces)
    def lining(face):
        middle = sum((mesh.verts[i] for i in face), Vector()) / len(face)
        way = sum((normals[i] for i in face), Vector())
        if middle.z > 1.03 or middle.z < 0.2 or way.length < 1e-6 or way.x * middle.x + way.y * (middle.y - 0.02) > 0:
            return False
        way.normalize()
        hit = solid.ray_cast(middle - way * 0.001, -way, 0.032)
        return hit[1] is not None and abs(hit[1].dot(way)) > 0.5
    turned_ = [tuple(twin[i] for i in reversed(face)) for face in faces if all(i in twin for i in face) and not lining(face)]
    if len(turned_) < 400:
        return points, turned_, skins
    data = bpy.data.meshes.new("ink")
    data.from_pydata(points, [], turned_)
    obj = bpy.data.objects.new("ink", data)
    bpy.context.scene.collection.objects.link(obj)
    bones = list(dict.fromkeys(bone for blend in skins for bone in blend))
    groups = {bone: obj.vertex_groups.new(name=bone) for bone in bones}
    for i, blend in enumerate(skins):
        for bone, weight in blend.items():
            groups[bone].add([i], weight / sum(blend.values()), "REPLACE")
    thin = obj.modifiers.new("thin", "DECIMATE")
    thin.ratio = keep
    bpy.context.view_layer.update()
    made = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    # Thinning can flip a face over a sharp fold, and a flipped one shows as a black hole.
    skin = BVHTree.FromPolygons(points, turned_)
    def right_way(face):
        near = skin.find_nearest(face.center)
        return near[1] is None or near[1].dot(face.normal) > -0.05
    out = ([v.co.copy() for v in made.vertices], [tuple(p.vertices) for p in made.polygons if right_way(p)],
           [dict(sorted(((bones[g.group], g.weight) for g in v.groups if g.weight > 0), key=lambda kv: -kv[1])[:4]) or {"Hips": 1.0} for v in made.vertices])
    bpy.data.objects.remove(obj, do_unlink=True)
    return out


# The share of its faces each kind of part keeps. Faces and what is drawn on them are small and seen closest: they keep all.
KEEP = {"hair": 0.55, "top": 0.48, "bottom": 0.48, "shoes": 0.44, "hat": 0.48, "extra": 0.48}
INK_KEEP = {"hair": 0.34, "top": 0.42, "bottom": 0.42, "head": 0.42, "body": 0.42}
# How far, in metres, a thinned surface may stray from the full one. Prints and seams lie two millimetres over the cloth.
STRAY = {"hair": 0.006, "shoes": 0.0025}
# A piece with fewer faces than this is a detail, such as a button, a stitch or a patch, and is left alone.
DETAIL = 150


def pieces(count, faces):
    """Which separate piece each vertex belongs to."""
    up = list(range(count))

    def top(i):
        while up[i] != i:
            up[i] = up[up[i]]
            i = up[i]
        return i
    for face in faces:
        for i in face[1:]:
            up[top(i)] = top(face[0])
    return [top(i) for i in range(count)]


def strays(verts, skin, made):
    """How far the thinned surface `made` is from the full one, whichever side it is measured from."""
    points = [v.co for v in made.vertices]
    flat = [tuple(p.vertices) for p in made.polygons]
    full, less = BVHTree.FromPolygons(verts, skin), BVHTree.FromPolygons(points, flat)
    far = max(less.find_nearest(v)[3] for v in verts)
    for face in flat:
        far = max(far, full.find_nearest(sum((points[i] for i in face), Vector()) / len(face))[3])
        for a, b in zip(face, face[1:] + face[:1]):
            far = max(far, full.find_nearest((points[a] + points[b]) / 2)[3])
    return far


def thinned(mesh, faces, normals, keep, kind):
    """The mesh with fewer faces, taken where the large pieces are flattest. Each point gets the paint, the weights and,
    above all, the way of facing the light of the full surface there, so the thinner one is shaded the same."""
    # Bent four-sided faces are split here, the way the exporter would; split across the other corners they lie elsewhere.
    split = bpy.data.meshes.new("split")
    split.from_pydata(mesh.verts, [], faces)
    split.calc_loop_triangles()
    faces, colors = [tuple(t.vertices) for t in split.loop_triangles], [mesh.paints[t.polygon_index] for t in split.loop_triangles]
    bpy.data.meshes.remove(split)
    whole = pieces(len(mesh.verts), faces)
    size = {}
    for face in faces:
        size[whole[face[0]]] = size.get(whole[face[0]], 0) + len(face) - 2
    out, ways, twin = Mesh(), [], {}
    held = {}
    for i, piece in enumerate(whole):
        held.setdefault(piece, []).append(mesh.verts[i])

    def bead(piece):
        """Small, and as deep as it is wide: its roundness comes from the light, not from its faces."""
        if not 60 <= size.get(piece, 0) < DETAIL:
            return False
        spans = [max(v[k] for v in held[piece]) - min(v[k] for v in held[piece]) for k in range(3)]
        return min(spans) > 0.4 * max(spans)
    beads = {piece for piece in size if bead(piece)}

    big = [face for face in faces if size[whole[face[0]]] >= DETAIL]
    layers = BVHTree.FromPolygons(mesh.verts, big) if big else None

    def lined(piece):
        """Cloth over another layer, as a skirt over its lining. Thinned, the two bend differently where the legs move,
        and one shows through the other."""
        own = [face for face in big if whole[face[0]] == piece]
        close = 0
        for face in own:
            middle = sum((mesh.verts[i] for i in face), Vector()) / 3
            way = (mesh.verts[face[1]] - mesh.verts[face[0]]).cross(mesh.verts[face[2]] - mesh.verts[face[0]]).normalized()
            close += any(layers.ray_cast(middle + way * side * 0.0003, way * side, 0.024)[0] for side in (1, -1))
        return close > 0.3 * len(own)
    # Locks of hair lie on one another anyway, and shoes hardly bend.
    plain_ = {piece for piece in size if size[piece] >= DETAIL and (kind in ("hair", "shoes") or not lined(piece))}
    large = []
    for face, paint in zip(faces, colors):
        # Bare legs are left alone too: any slimmer and their outline shows as a dark sliver between them.
        if paint != "skin" and (whole[face[0]] in plain_ or whole[face[0]] in beads):
            large.append((face, paint))
            continue
        for i in face:
            if i not in twin:
                twin[i] = len(out.verts)
                out.verts.append(mesh.verts[i])
                out.tones.append(mesh.tones[i])
                out.weights.append(mesh.weights[i])
                ways.append(normals[i])
                if i in mesh.uvs:
                    out.uvs[twin[i]] = mesh.uvs[i]
        out.faces.append(tuple(twin[i] for i in face))
        out.paints.append(paint)
    by_piece = {}
    for face, paint in large:
        # All the beads go together, which is quicker.
        by_piece.setdefault("beads" if whole[face[0]] in beads else whole[face[0]], []).append((face, paint))
    for name, piece in by_piece.items():
        kinds = sorted({paint for _, paint in piece})
        used = list(dict.fromkeys(i for face, _ in piece for i in face))
        place = {i: n for n, i in enumerate(used)}
        verts = [mesh.verts[i] for i in used]
        skin = [tuple(place[i] for i in face) for face, _ in piece]
        data = bpy.data.meshes.new("full")
        data.from_pydata(verts, [], skin)
        touching = [set() for _ in used]
        for polygon, (_, paint) in zip(data.polygons, piece):
            polygon.material_index = kinds.index(paint)
            for i in polygon.vertices:
                touching[i].add(paint)
        for _ in kinds:
            data.materials.append(None)
        obj = bpy.data.objects.new("full", data)
        bpy.context.scene.collection.objects.link(obj)
        less = obj.modifiers.new("less", "DECIMATE")
        less.ratio = 0.5 if name == "beads" else keep
        if len(kinds) > 1 and name != "beads":
            # The line where two paints meet stays where it was drawn.
            free = obj.vertex_groups.new(name="free")
            free.add([i for i, paints in enumerate(touching) if len(paints) < 2], 1.0, "REPLACE")
            less.vertex_group, less.vertex_group_factor = "free", 10.0
            # So only the plain cloth between the lines can give any faces up, and not more than its share.
            plain = sum(all(len(touching[i]) < 2 for i in face) for face in skin) / len(skin)
            less.ratio = 1 - (1 - keep) * plain * 0.8
        # As thin as it can go without leaving the surface it stands for.
        while True:
            bpy.context.view_layer.update()
            made = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
            if name == "beads" or less.ratio > 0.97 or strays(verts, skin, made) <= STRAY.get(kind, 0.0015):
                break
            less.ratio = min(1.0, less.ratio + 0.1)
        tree = BVHTree.FromPolygons(verts, skin)
        sides = [sum((normals[used[i]] for i in face), Vector()) for face in skin]
        base = len(out.verts)
        for v in made.vertices:
            near = tree.find_nearest_range(v.co, 0.012) or [tree.find_nearest(v.co)]
            # Cloth has two sides close together: take the one that faces the same way.
            same = [hit for hit in near if sides[hit[2]].dot(v.normal) > 0] or near
            spot, _, face, _ = min(same, key=lambda hit: hit[3])
            corners = [used[i] for i in skin[face]]
            shares = poly_3d_calc([mesh.verts[i] for i in corners], spot)
            blend, tone, way = {}, 0.0, Vector()
            for i, share in zip(corners, shares):
                total = sum(mesh.weights[i].values())
                for bone, weight in mesh.weights[i].items():
                    blend[bone] = blend.get(bone, 0) + weight / total * share
                tone += mesh.tones[i] * share
                way += normals[i] * share
            if all(i in mesh.uvs for i in corners):
                out.uvs[len(out.verts)] = tuple(sum(mesh.uvs[i][k] * share for i, share in zip(corners, shares)) for k in (0, 1))
            out.verts.append(v.co.copy())
            out.tones.append(tone)
            out.weights.append(dict(sorted(((b, w) for b, w in blend.items() if w > 0), key=lambda kv: -kv[1])[:4]))
            ways.append(way.normalized() if way.length > 0.1 else Vector(v.normal))
        for polygon in made.polygons:
            out.faces.append(tuple(base + i for i in polygon.vertices))
            out.paints.append(kinds[polygon.material_index])
        bpy.data.objects.remove(obj, do_unlink=True)
    return out, ways


# The paints of each part that take a print, from the store's catalogue.
PRINTED = {}
for _item in json.loads((ASSETS / "store/catalog.json").read_text(encoding="utf-8"))["items"]:
    for _part in _item["parts"]:
        PRINTED.setdefault(_part, set()).update(_item.get("prints", ()))
# The size of one repeat of a print, in metres: large enough to read from the game's camera.
REPEAT = 0.22
CONES = ("top.moondress", "top.kaftan")


def cloth_places(name, points, weights, normals):
    """Where a face lies on its print, in repeats. Each sleeve, leg and body is rolled out flat, joined at the back or
    underneath; level places are laid flat from above; bags and shoes from their six sides."""
    kind = name.split(".")[0]
    middle = sum(points, Vector()) / len(points)
    normal = sum(normals, Vector())
    normal = normal.normalized() if normal.length > 1e-6 else Vector((0, 0, 1))
    share = {}
    for blend in weights:
        total = sum(blend.values()) or 1
        for bone, weight in blend.items():
            share[bone] = share.get(bone, 0) + weight / total / len(weights)

    def rolled(center, along, ahead, count, far):
        """Round `along`; `ahead` is the way opposite the join. A corner must come out the same for every face that
        shares it, or the file grows by half: `center` may only depend on the point."""
        ahead = (ahead - along * ahead.dot(along)).normalized()
        aside = along.cross(ahead)
        angle = lambda p: atan2((p - center(p)).dot(aside), (p - center(p)).dot(ahead))
        around_ = angle(middle)
        out = []
        for p in points:
            a = angle(p)
            a += 2 * pi * round((around_ - a) / (2 * pi))
            out.append((a / (2 * pi) * count, far(p)))
        return out

    up = Vector((0, 0, 1))
    if kind in ("shoes", "back") or name in ("extra.backpack", "extra.giftpack"):
        axis = max(range(3), key=lambda k: abs(normal[k]))
        a, b = ((1, 2), (0, 2), (0, 1))[axis]
        return [(p[a] / REPEAT, p[b] / REPEAT) for p in points]
    for side, left in SIDES:
        if sum(share.get(left + bone, 0) for bone in ("Arm", "ForeArm", "Hand")) > 0.5 and kind == "top":
            s, e, w = at(left + "Arm"), at(left + "ForeArm"), at(left + "Hand")
            upper = (middle - e).dot((w - s).normalized()) < 0
            a, b, before = (s, e, 0) if upper else (e, w, (e - s).length)
            along = (b - a).normalized()
            return rolled(lambda p: a, along, Vector((side, 0, 0.35)), 2, lambda p: -(before + (p - a).dot(along)) / REPEAT)
        if kind == "bottom" and middle.z < 0.86 and middle.x * side > 0:
            return rolled(lambda p: down_leg(side, p.z), up, Vector((side, 0, 0)), 3, lambda p: p.z / REPEAT)
    if kind == "hat":
        # A dome: rolled round the sides, laid flat over the crown.
        rise = lambda p: atan2(p.z - SKULL.z, Vector((p.x - SKULL.x, p.y - SKULL.y)).length)
        if normal.z < 0.78 and rise(middle) < radians(52):
            return rolled(lambda p: Vector((SKULL.x, SKULL.y, 0)), up, Vector((0, -1, 0)), 7, lambda p: rise(p) * 0.31 / REPEAT)
        return [(p.x / REPEAT, p.y / REPEAT) for p in points]
    if abs(normal.z) > 0.78:
        return [(p.x / REPEAT, p.y / REPEAT) for p in points]
    if kind == "extra":
        return rolled(lambda p: Vector((0, 0.046, 0)), up, Vector((0, -1, 0)), 4, lambda p: p.z / REPEAT)
    if name in CONES and middle.z < 1.02:
        # A flared skirt is cut from a ring, so its print fans out and is never stretched.
        spread, top = 0.21, 0.72
        flat = rolled(lambda p: Vector((0, 0.028, 0)), up, Vector((0, -1, 0)), 1, lambda p: top + (1.04 - p.z) * 1.03)
        return [(far * sin(a * 2 * pi * spread) / REPEAT, -far * cos(a * 2 * pi * spread) / REPEAT) for a, far in flat]
    return rolled(lambda p: Vector((0, 0.030, 0)), up, Vector((0, -1, 0)), 5, lambda p: p.z / REPEAT)


def build(name, rig, materials):
    """Make the part `name` as a mesh skinned to `rig`, with its ink line around it."""
    mesh = Mesh()
    PARTS[name](mesh)
    printed = PRINTED.get(name, set())
    form = bpy.data.meshes.new("form")
    form.from_pydata(mesh.verts, [], mesh.faces)
    outward(form)
    faces = [tuple(p.vertices) for p in form.polygons]
    normals = [Vector(v.normal) for v in form.vertices]
    bpy.data.meshes.remove(form)
    # The ink: the same skin pushed out and turned inside out.
    shell, shell_faces, shell_weights = outline(mesh, faces, normals, 0.42 if "--full" in sys.argv else INK_KEEP.get(name.split(".")[0], 0.27))
    keep = KEEP.get(name.split(".")[0], 1.0)
    if keep < 1 and "--full" not in sys.argv:
        mesh, normals = thinned(mesh, faces, normals, keep, name.split(".")[0])
        faces = list(mesh.faces)
    verts, tones, weights, paints = list(mesh.verts), list(mesh.tones), list(mesh.weights), list(mesh.paints)
    base = len(verts)
    verts += shell
    tones += [1.0] * len(shell)
    weights += shell_weights
    faces += [tuple(base + i for i in face) for face in shell_faces]
    paints += ["ink"] * len(shell_faces)
    if name.split(".")[0] in ("hair", "head") or name[5:] in WHISKERS:
        normals = [rounded(name, v, n) for v, n in zip(mesh.verts, normals)]
    data = bpy.data.meshes.new(name)
    into = rig.matrix_world.inverted()
    data.from_pydata([into @ v for v in verts], [], faces)
    used = sorted(set(paints))
    for paint in used:
        data.materials.append(materials[paint])
    for polygon, paint in zip(data.polygons, paints):
        polygon.material_index = used.index(paint)
        polygon.use_smooth = True
    shade = data.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    for i, tone in enumerate(tones):
        # Shade leans to plum rather than grey, as a painter's would.
        gone = 1 - min(tone, 1.0)
        shade.data[i].color = (max(1 - gone * 0.88, 0), max(1 - gone * 1.16, 0), max(1 - gone * 0.98, 0), 1.0)
    if mesh.uvs or "hair" in used:
        layer = data.uv_layers.new(name="UVMap")
        for loop in data.loops:
            i = loop.vertex_index
            layer.data[loop.index].uv = mesh.uvs.get(i, PLAIN)
    if printed & set(used):
        layer = data.uv_layers.new(name="UVMap")
        # Blender starts every face with a layout of its own, which would tear the pieces that take no print.
        layer.data.foreach_set("uv", [0.0] * (2 * len(data.loops)))
        for polygon, paint in zip(data.polygons, paints):
            if paint in printed:
                places = cloth_places(name, [verts[i] for i in polygon.vertices], [weights[i] for i in polygon.vertices], [normals[i] for i in polygon.vertices])
                for loop, place in zip(polygon.loop_indices, places):
                    layer.data[loop].uv = place
    if keep < 1 or name.split(".")[0] in ("hair", "head"):
        spun = into.to_3x3()
        # The ink takes no light; its normals only have to be there.
        full = normals + [Vector((0, 0, 1))] * len(shell)
        data.normals_split_custom_set_from_vertices([(spun @ n).normalized() for n in full])
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    groups = {}
    for i, blend in enumerate(weights):
        total = sum(blend.values())
        for bone, weight in blend.items():
            if weight <= 0.004 * total:
                continue
            if bone not in groups:
                groups[bone] = obj.vertex_groups.new(name="mixamorig:" + bone)
            groups[bone].add([i], weight / total, "REPLACE")
    obj.parent = rig
    obj.modifiers.new("Armature", "ARMATURE").object = rig
    return obj


def fit_headphones():
    """The headphones were made for a smaller head."""
    tool = bpy.data.objects.get("Tool_Headphones")
    if not tool:
        return
    old, place = Vector((0.004, 0.040, 1.668)), tool.matrix_world
    back = place.inverted()
    for vertex in tool.data.vertices:
        off = place @ vertex.co - old
        vertex.co = back @ (Vector((0, 0.066, 1.690)) + Vector((off.x * 1.62, off.y * 1.45, off.z * 1.50)))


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
    fit_headphones()
    return rig


def outfit(look):
    return ["body.head", "body.arms", *look["parts"]]


def unused(book):
    """Leaves out the vertex data nothing points to any more."""
    kept = {n for shape in book["meshes"] for piece in shape["primitives"] for n in (*piece["attributes"].values(), piece["indices"])}
    kept |= {skin["inverseBindMatrices"] for skin in book.get("skins", ())}
    kept |= {n for clip in book.get("animations", ()) for step in clip["samplers"] for n in (step["input"], step["output"])}
    gone = {entry["bufferView"] for n, entry in enumerate(book["accessors"]) if n not in kept} - {book["accessors"][n]["bufferView"] for n in kept}
    fresh = {old: new for new, old in enumerate(sorted(kept))}
    views = {old: new for new, old in enumerate(n for n in range(len(book["bufferViews"])) if n not in gone)}
    book["accessors"] = [book["accessors"][n] for n in sorted(kept)]
    book["bufferViews"] = [book["bufferViews"][n] for n in views]
    for entry in (*book["accessors"], *book.get("images", ())):
        entry["bufferView"] = views[entry["bufferView"]]
    for shape in book["meshes"]:
        for piece in shape["primitives"]:
            piece["attributes"] = {name: fresh[n] for name, n in piece["attributes"].items()}
            piece["indices"] = fresh[piece["indices"]]
    for skin in book.get("skins", ()):
        skin["inverseBindMatrices"] = fresh[skin["inverseBindMatrices"]]
    for clip in book.get("animations", ()):
        for step in clip["samplers"]:
            step["input"], step["output"] = fresh[step["input"]], fresh[step["output"]]


def pack(path):
    """Stores tints in bytes and bone weights in shorts, a third less to download. Bevy widens both again as it loads."""
    data = path.read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    book, body = json.loads(data[20:20 + size]), data[28 + size:]
    small = {}
    for shape in book["meshes"]:
        printed = PRINTED.get(shape["name"])
        for piece in shape["primitives"]:
            # Only cloth that takes a print needs its places.
            if printed and book["materials"][piece["material"]]["name"] not in printed:
                piece["attributes"].pop("TEXCOORD_0", None)
    unused(book)
    for shape in book["meshes"]:
        for piece in shape["primitives"]:
            for name in ("COLOR_0", "WEIGHTS_0"):
                if name in piece["attributes"]:
                    small[piece["attributes"][name]] = name
    views = [body[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]] for v in book["bufferViews"]]
    for number, name in small.items():
        entry = book["accessors"][number]
        wide = {"VEC3": 3, "VEC4": 4}[entry["type"]]
        view = views[entry["bufferView"]]
        if entry["componentType"] != 5126 or entry.get("byteOffset", 0) or len(view) != entry["count"] * wide * 4:
            continue
        values = np.frombuffer(view, "<f4").reshape(-1, wide)
        if name == "COLOR_0":
            values = np.concatenate([values, np.ones((len(values), 1), "f4")], 1)[:, :4]
            made, entry["componentType"] = np.rint(np.clip(values, 0, 1) * 255).astype("u1"), 5121
        else:
            whole = np.rint(values * 65535).astype("i8")
            # They must still add up to one.
            whole[np.arange(len(whole)), whole.argmax(1)] += 65535 - whole.sum(1)
            made, entry["componentType"] = whole.astype("<u2"), 5123
        entry["type"], entry["normalized"] = "VEC4", True
        for bound in ("min", "max"):
            entry.pop(bound, None)
        views[entry["bufferView"]] = made.tobytes()
    out = bytearray()
    for view, part_ in zip(book["bufferViews"], views):
        view["byteOffset"], view["byteLength"] = len(out), len(part_)
        out += part_ + bytes(-len(part_) % 4)
    book["buffers"][0]["byteLength"] = len(out)
    head = json.dumps(book, separators=(",", ":"), ensure_ascii=False).encode()
    head += b" " * (-len(head) % 4)
    path.write_bytes(struct.pack("<4sIIII", b"glTF", 2, 28 + len(head) + len(out), len(head), 0x4E4F534A) + head
                     + struct.pack("<II", len(out), 0x004E4942) + out)


def export(path, rig):
    rig.data.pose_position = "POSE"
    bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", export_extras=True,
                              export_yup=True, export_animations=True,
                              export_animation_mode="ACTIONS")
    pack(path)


def carried(outfits):
    """The parts a game file carries: only what someone in cast.json wears, to keep the download small."""
    return list(PARTS) if "--all-parts" in sys.argv else [n for n in PARTS if any(n in worn for worn in outfits)]


def creator_parts(kinds=None):
    """The parts a player can choose for their farmer, all of them or only of some kinds."""
    return [name for kind, choices in CREATOR["options"].items() if kinds is None or kind in kinds
            for choice in choices for name in (*choice["parts"], *([choice["underHat"]] if "underHat" in choice else []))]


def make_player():
    rig = skeleton()
    paints = palette(CAST["player"]["colors"])
    materials = {name: material(name, code) for name, code in paints.items()}
    worn = outfit(CAST["player"])
    for name in carried([worn]):
        # The game shows the parts marked worn; the rest are its wardrobe.
        build(name, rig, materials)["worn"] = name in worn
    export(OUT / "player.glb", rig)


def bare_rig(clips=None):
    """The skeleton without its tools, keeping only `clips`."""
    rig = skeleton()
    for obj in list(bpy.data.objects):
        if obj.name.startswith(("Tool_", "Tip_", "Slot_")):
            bpy.data.objects.remove(obj, do_unlink=True)
    for track in list(rig.animation_data.nla_tracks):
        rig.animation_data.nla_tracks.remove(track)
    for action in list(bpy.data.actions):
        if clips and action.name not in clips:
            bpy.data.actions.remove(action)
    return rig


def make_villagers():
    """One wardrobe for every villager; the game picks each one's parts and colours."""
    rig = bare_rig(VILLAGER_CLIPS)
    materials = {name: material(name, code) for name, code in palette({}).items()}
    for name in carried([*(outfit(look) for look in CAST["villagers"]), *(club["parts"] for club in CAST["clubs"].values()), [n for n in creator_parts() if n not in CAST["player"]["parts"]]]):
        build(name, rig, materials)
    export(OUT / "villagers.glb", rig)


def make_football():
    """The kit bag of the football pitch, with every move of a match."""
    rig = bare_rig(("idle", "walk", "run"))
    football.moves(rig)
    materials = {name: material(name, code) for name, code in palette({}).items()}
    for name in carried([*(outfit(look) for _, look in SQUADS), [name for name in PARTS if name.startswith("number.")], creator_parts(FACES_OF_PLAYERS)]):
        build(name, rig, materials)
    export(OUT / "football.glb", rig)


def make_stances():
    """How the villagers stand about: moves alone, for the bones they arrive with."""
    rig = bare_rig(("idle", "walk"))
    stances.make(rig)
    path = OUT / "stances.glb"
    rig.data.pose_position = "POSE"
    bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", export_yup=True, export_animations=True,
                              export_animation_mode="ACTIONS", export_frame_step=3)
    turns_only(path)


def turns_only(path):
    """Leaves each clip the turns of the bones and where the hips are, so sizes stay the game's to set."""
    data = path.read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    book, body = json.loads(data[20:20 + size]), data[28 + size:]
    for clip in book["animations"]:
        kept = [c for c in clip["channels"] if c["target"]["path"] == "rotation"
                or (c["target"]["path"] == "translation" and book["nodes"][c["target"]["node"]]["name"] == "mixamorig:Hips")]
        used = sorted({c["sampler"] for c in kept})
        clip["samplers"] = [clip["samplers"][n] for n in used]
        clip["channels"] = [{**c, "sampler": used.index(c["sampler"])} for c in kept]
    book.setdefault("meshes", [])
    unused(book)
    out = bytearray()
    for view in book["bufferViews"]:
        start = view.get("byteOffset", 0)
        view["byteOffset"] = len(out)
        out += body[start:start + view["byteLength"]] + bytes(-view["byteLength"] % 4)
    if not book["meshes"]:
        del book["meshes"]
    book["buffers"][0]["byteLength"] = len(out)
    head = json.dumps(book, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    path.write_bytes(struct.pack("<4sIIII", b"glTF", 2, 28 + len(head) + len(out), len(head), 0x4E4F534A) + head
                     + struct.pack("<II", len(out), 0x004E4942) + out)


def make_store():
    """What the store sells, in a file of its own: it is only fetched once someone wears a thing from there."""
    catalog = json.loads((ASSETS / "store/catalog.json").read_text(encoding="utf-8"))
    sold = [part_ for item in catalog["items"] for more in (item, *item.get("upgrades", ())) for part_ in more.get("parts", ())] + [catalog["underHat"]["wears"]]
    unknown = set(sold) - set(PARTS)
    if unknown:
        raise SystemExit(f"catalog.json names unknown parts: {sorted(unknown)}")
    rig = bare_rig(("idle",))
    materials = {name: material(name, code) for name, code in palette({}).items()}
    for name in carried([sold]):
        build(name, rig, materials)
    export(ASSETS / "store/wardrobe.glb", rig)


# --- pictures ---------------------------------------------------------------------------------

def cel(made):
    """Shades a material in two flat steps, for the pictures only."""
    nodes, links = made.node_tree.nodes, made.node_tree.links
    out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
    glow = nodes.new("ShaderNodeEmission")
    links.new(glow.outputs[0], out.inputs["Surface"])
    base = nodes["blend"].outputs["Result"]
    if made.name.split(".")[0] == "blush":
        clear_, part_ = nodes.new("ShaderNodeBsdfTransparent"), nodes.new("ShaderNodeMixShader")
        links.new(nodes["sheen"].outputs["Alpha"], part_.inputs[0])
        links.new(clear_.outputs[0], part_.inputs[1])
        links.new(glow.outputs[0], part_.inputs[2])
        links.new(part_.outputs[0], out.inputs["Surface"])
    if made.name.split(".")[0] in ("ink", "glint", "pupil", "white", "eyes", "liner", "mouth", "tongue", "blush"):
        links.new(base, glow.inputs["Color"])
        return
    light = nodes.new("ShaderNodeBsdfDiffuse")
    light.inputs["Color"].default_value = (1, 1, 1, 1)
    seen = nodes.new("ShaderNodeShaderToRGB")
    links.new(light.outputs[0], seen.inputs[0])
    steps = nodes.new("ShaderNodeValToRGB")
    ramp = steps.color_ramp
    ramp.interpolation = "LINEAR"
    skin = made.name.split(".")[0] == "skin"
    ramp.elements[0].position, ramp.elements[0].color = (0.03 if skin else 0.10), ((0.93, 0.74, 0.67, 1) if skin else (0.62, 0.46, 0.51, 1))
    ramp.elements[1].position, ramp.elements[1].color = (0.10 if skin else 0.22), (1, 1, 1, 1)
    links.new(seen.outputs[0], steps.inputs[0])
    lit = nodes.new("ShaderNodeMix")
    lit.data_type, lit.blend_type = "RGBA", "MULTIPLY"
    lit.inputs["Factor"].default_value = 1.0
    links.new(base, lit.inputs["A"])
    links.new(steps.outputs[0], lit.inputs["B"])
    links.new(lit.outputs["Result"], glow.inputs["Color"])


def stage(size, back="#b9b4c9"):
    scene = bpy.context.scene
    # Blender 5 took the "next" off its name.
    scene.render.engine = "BLENDER_EEVEE" if bpy.app.version >= (5,) else "BLENDER_EEVEE_NEXT"
    scene.eevee.taa_render_samples = 24
    scene.render.resolution_x, scene.render.resolution_y = size
    scene.render.film_transparent = back is None
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs["Color"].default_value = (*[linear(c) for c in rgb(back or "#000000")], 1)
    # The sky is only a backdrop: lighting the figure too would wash out the flat steps.
    nodes, links = world.node_tree.nodes, world.node_tree.links
    seen = nodes.new("ShaderNodeLightPath")
    links.new(seen.outputs["Is Camera Ray"], nodes["Background"].inputs["Strength"])
    light = bpy.data.lights.new("sun", "SUN")
    light.energy, light.angle = 3.0, radians(2)
    lamp = bpy.data.objects.new("sun", light)
    scene.collection.objects.link(lamp)
    camera = bpy.data.cameras.new("eye")
    camera.type = "ORTHO"
    eye = bpy.data.objects.new("eye", camera)
    scene.collection.objects.link(eye)
    scene.camera = eye


def shoot(path, angle, middle=1.02, tall=2.25, down=5.0, aside=0.0):
    scene = bpy.context.scene
    eye, lamp = scene.camera, bpy.data.objects["sun"]
    spin = Matrix.Rotation(radians(angle), 4, "Z")
    eye.data.ortho_scale = tall * max(1, scene.render.resolution_x / scene.render.resolution_y)
    eye.location = spin @ Vector((aside, -5, middle + 5 * sin(radians(down)) / cos(radians(down))))
    eye.rotation_euler = (radians(90 - down), 0, radians(angle))
    lamp.rotation_euler = (radians(48), 0, radians(angle - 26))
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def pose(rig, clip="idle", frame=0):
    rig.data.pose_position = "POSE"
    action = bpy.data.actions[clip]
    rig.animation_data.action, rig.animation_data.action_slot = action, action.slots[0]
    bpy.context.scene.frame_set(frame)


def dressed(look, parts=None):
    """A character standing in the scene, ready for its picture."""
    rig = bare_rig()
    materials = {n: material(n, c) for n, c in palette(look["colors"]).items()}
    for made in materials.values():
        cel(made)
    for name in parts or outfit(look):
        build(name, rig, materials)
    return rig


def looks():
    return {look["id"]: look for look in [{"id": "farmer", **CAST["player"]}, *CAST["villagers"], *(look for _, look in SQUADS if look["id"] not in {v["id"] for v in CAST["villagers"]})]}


VIEWS = (("front", 0), ("angle", 35), ("side", 90), ("rear", 145), ("back", 180))


def preview(folder, wanted):
    """Render each character, standing in its idle pose, to `folder`."""
    folder.mkdir(parents=True, exist_ok=True)
    for name, look in looks().items():
        if wanted and name not in wanted:
            continue
        rig = dressed(look)
        if "stance" in look:
            # Leaves the clip off afterwards, so that the build stays put.
            stances.make(rig)
            pose(rig, look["stance"], 12)
            held = {bone.name: bone.matrix_basis.copy() for bone in rig.pose.bones}
            rig.animation_data_clear()
            for bone in rig.pose.bones:
                bone.matrix_basis = held[bone.name]
            stances.grow(rig, CAST["builds"][look["build"]])
        else:
            pose(rig)
        stage((560, 900))
        for view, angle in VIEWS if "--face" not in sys.argv else ():
            shoot(folder / f"{name}-{view}.png", angle)
        bpy.context.scene.render.resolution_x = 900
        shoot(folder / f"{name}-face.png", 14, 1.72, 0.78)


# Where to look at each kind of choice: the angle, the height of its middle and how much shows.
THUMBS = {"head": (0, 1.60, 0.76), "eyes": (0, 1.62, 0.44), "brows": (0, 1.68, 0.40), "nose": (24, 1.55, 0.25), "mouth": (0, 1.47, 0.24),
          "cheeks": (0, 1.54, 0.44), "glasses": (0, 1.62, 0.66), "hair": (28, 1.60, 0.98), "beard": (14, 1.52, 0.72),
          "top": (14, 0.98, 0.92), "bottom": (14, 0.62, 0.98), "shoes": (34, 0.16, 0.50), "bag": (0, 0.92, 1.0)}


def thumbnails():
    """A picture of every choice in the character creator, on the default farmer."""
    folder = OUT / "creator"
    folder.mkdir(exist_ok=True)
    options = CREATOR["options"]
    look = looks()["farmer"]
    rig = dressed(look, list(dict.fromkeys(outfit(look) + creator_parts() + ["hair.cropped"])))
    pose(rig)
    stage((176, 176), None)
    scene = bpy.context.scene
    scene.render.image_settings.file_format = "WEBP"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.quality = 82
    base = {kind: next(o for o in options[kind] if o["id"] == CREATOR["default"][kind]) for kind in options}
    for kind, choices in options.items():
        for choice in choices:
            if not choice["parts"]:
                continue
            worn = {**base, kind: choice}
            if kind in ("head", "brows"):
                worn["hair"] = {"parts": ["hair.cropped"]}
            if kind in ("top", "bottom"):
                worn["bag"] = {"parts": []}
            if choice.get("whole"):
                worn["bottom"] = {"parts": []}
            shown = {"body.head", "body.arms", *(part_ for one in worn.values() for part_ in one["parts"])}
            for obj in bpy.data.objects:
                if obj.name in PARTS:
                    obj.hide_render = obj.name not in shown
            angle, middle, tall = THUMBS[kind]
            shoot(folder / f"{kind}-{choice['id']}.webp", angle, middle, tall)


def closeups(folder, wanted):
    """Every part named, or in a slot named, on the farmer's head: from the front and from behind."""
    folder.mkdir(parents=True, exist_ok=True)
    names = [n for n in PARTS if n in wanted or n.split(".")[0] in wanted]
    look = looks()["farmer"]
    rig = dressed(look, list(dict.fromkeys(outfit(look) + names)))
    pose(rig)
    stage((560, 640))
    for name in names:
        worn = [n for n in outfit(look) if n.split(".")[0] != name.split(".")[0] and n != "extra.satchel"] + [name]
        for obj in bpy.data.objects:
            if obj.name in PARTS:
                obj.hide_render = obj.name not in worn
        if name.startswith("hair."):
            for view, angle in zip("abcd", (0, 40, 90, 165)):
                shoot(folder / f"{name}-{view}.png", angle, 1.64, 0.92)
        else:
            shoot(folder / f"{name}-a.png", 0, 1.70, 0.62)
            shoot(folder / f"{name}-b.png", 40, 1.70, 0.62)
            shoot(folder / f"{name}-c.png", 90, 1.70, 0.62)


LOOKS = (("eyes.round", "brows.soft", "mouth.smile"), ("eyes.happy", "brows.soft", "mouth.laugh"),
         ("eyes.keen", "brows.stern", "mouth.flat"), ("eyes.wink", "brows.bold", "mouth.smirk"),
         ("eyes.star", "brows.soft", "mouth.laugh"), ("eyes.wide", "brows.worried", "mouth.oh"),
         ("eyes.rest", "brows.soft", "mouth.smile"), ("eyes.lash", "brows.worried", "mouth.frown"))
SHEET_HAIR = ("swept", "bob", "layers", "long", "ponytail", "bun", "pigtails", "sidebraid", "halfup", "curly", "wavy")
HAIRS = SHEET_HAIR + tuple(name[5:] for name in PARTS if name.startswith("hair.") and name[5:] not in (*SHEET_HAIR, "cropped", "tucked"))
POSES = (("idle", 0.0), ("walk", 0.3), ("run", 0.3), ("harvest", 0.5), ("sit", 0.5), ("water", 0.5), ("chop", 0.4), ("climb", 0.3))
CLOTHES = (("top.shirt",), ("top.shirt", "top.vest"), ("top.tee",), ("top.striped",), ("top.tank",), ("top.sweater",), ("top.hoodie",), ("top.jacket",),
           ("top.sailor",), ("top.blouse", "top.coat"), ("top.dress",), ("bottom.trousers",), ("bottom.jeans",), ("bottom.shorts",), ("bottom.overalls",),
           ("bottom.leggings",), ("bottom.skirt",), ("bottom.longskirt",), ("shoes.boots",), ("shoes.sneakers",), ("shoes.wellies",), ("shoes.loafers",), ("shoes.sandals",))
EXTRAS = (("hat.straw",), ("hat.cap",), ("hat.beanie",), ("hat.beret",), ("hat.bow",), ("hat.bucket",), ("hat.bandana",), ("hat.flowers",),
          ("face.glasses",), ("face.readers",), ("face.shades",),
          ("extra.satchel",), ("extra.scarf",), ("extra.apron",), ("extra.backpack",))
# Beards and moustaches, some worn together to show that they mix.
FACIAL = (("beard", "walrus"), ("longbeard", "moustache"), ("shortbeard", "chevron"), ("forkbeard", "handlebar"), ("braidbeard", "walrus"), ("chops", "moustache"),
          ("goatee", "pencil"), ("vandyke", "handlebar"), ("walrus",), ("moustache",), ("handlebar",), ("chevron",), ("pencil",), ("horseshoe",))


def sheet(folder):
    """Every piece of the farmer's design sheet, on clear backgrounds."""
    folder.mkdir(parents=True, exist_ok=True)
    look = looks()["farmer"]
    rig = dressed(look, list(PARTS))
    stage((560, 900), None)
    render = bpy.context.scene.render

    def wear(*names):
        for name in PARTS:
            bpy.data.objects[name].hide_render = name not in names

    def size(x, y):
        render.resolution_x, render.resolution_y = x, y
    full = outfit(look)
    pose(rig)
    wear(*full)
    for view, angle in VIEWS:
        shoot(folder / f"turn-{view}.png", angle)
    for clip, share in POSES:
        first, last = bpy.data.actions[clip].frame_range
        pose(rig, clip, round(mix(first, last, share)))
        size(760, 900)
        shoot(folder / f"pose-{clip}.png", 32)
    pose(rig)
    size(420, 420)
    plain = [n for n in full if n.split(".")[0] not in ("eyes", "brows", "mouth")]
    for i, face in enumerate(LOOKS):
        wear(*plain, *face)
        shoot(folder / f"face-{i}.png", 12, 1.745, 0.66)
    bare = [n for n in full if not n.startswith("hair.")]
    for hair in HAIRS:
        wear(*bare, "hair." + hair)
        shoot(folder / f"hair-{hair}.png", 26, 1.76, 0.86)
    for grown in FACIAL:
        wear(*full, *("face." + n for n in grown))
        shoot(folder / f"beard-{'-'.join(grown)}.png", 16, 1.60, 0.80)
    for worn in CLOTHES:
        wear(*worn)
        middle, tall = {"top": (1.20, 0.72), "bottom": (0.74, 0.86), "shoes": (0.17, 0.66)}[worn[0].split(".")[0]]
        if worn[0] == "bottom.overalls":
            middle, tall = 0.86, 1.06
        shoot(folder / f"wear-{worn[-1]}.png", 22, 1.05 if worn[-1] in ("top.dress", "top.coat") else middle,
              0.96 if worn[-1] in ("top.dress", "top.coat") else tall)
    for worn in EXTRAS:
        wear(*worn)
        slot = worn[0].split(".")[0]
        middle, tall = {"hat": (1.90, 0.94), "face": (1.62, 0.62), "extra": (1.12, 0.92)}[slot]
        if worn[0] == "extra.scarf":
            middle, tall = 1.40, 0.42
        shoot(folder / f"wear-{worn[0]}.png", 22, middle, tall)


def compose(folder, path, clothes_only=False):
    """Lays the pieces out as one labelled sheet: the whole design, or only the wardrobe."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    wide, high = (2450, wardrobe_height()) if clothes_only else (2800, 2850)
    scene = bpy.context.scene

    def paint(name, code=None, picture=None):
        made = bpy.data.materials.new(name)
        made.use_nodes = True
        nodes, links = made.node_tree.nodes, made.node_tree.links
        nodes.clear()
        out, glow = nodes.new("ShaderNodeOutputMaterial"), nodes.new("ShaderNodeEmission")
        if not picture:
            glow.inputs["Color"].default_value = (*[linear(c) for c in rgb(code)], 1)
            links.new(glow.outputs[0], out.inputs[0])
            return made
        image, clear, blend = nodes.new("ShaderNodeTexImage"), nodes.new("ShaderNodeBsdfTransparent"), nodes.new("ShaderNodeMixShader")
        image.image, image.extension = picture, "EXTEND"
        links.new(image.outputs["Color"], glow.inputs["Color"])
        links.new(image.outputs["Alpha"], blend.inputs[0])
        links.new(clear.outputs[0], blend.inputs[1])
        links.new(glow.outputs[0], blend.inputs[2])
        links.new(blend.outputs[0], out.inputs[0])
        made.surface_render_method = "BLENDED"
        return made

    level = [0.0]

    def card(x, y, w, h, made):
        """A flat card with its top left corner at (x, y), each above the last."""
        level[0] += 0.01
        data = bpy.data.meshes.new("card")
        data.from_pydata([(x, -y - h, level[0]), (x + w, -y - h, level[0]), (x + w, -y, level[0]), (x, -y, level[0])], [], [(0, 1, 2, 3)])
        data.uv_layers.new()
        for loop, uv in zip(data.uv_layers[0].data, ((0, 0), (1, 0), (1, 1), (0, 1))):
            loop.uv = uv
        data.materials.append(made)
        scene.collection.objects.link(bpy.data.objects.new("card", data))

    def write(text, x, y, tall, made, align="CENTER"):
        level[0] += 0.01
        data = bpy.data.curves.new("words", "FONT")
        data.body, data.size, data.align_x, data.align_y = text, tall, align, "CENTER"
        data.materials.append(made)
        words = bpy.data.objects.new("words", data)
        words.location = (x, -y, level[0])
        scene.collection.objects.link(words)

    def show(name, x, y, h):
        """A picture `h` high, centred on `x` with its top at `y`."""
        picture = bpy.data.images.load(str(folder / f"{name}.png"))
        w = h * picture.size[0] / picture.size[1]
        card(x - w / 2, y, w, h, paint(name, picture=picture))

    panel, dark, light = paint("panel", "#cdc8dc"), paint("dark", "#3a3350"), paint("light", "#fbf3e4")

    def frame(title, x, y, w, h):
        card(x, y, w, h, panel)
        card(x + 24, y - 20, 26 + 16.5 * len(title), 44, dark)
        write(title, x + 37 + 8.25 * len(title), y + 1, 30, light)
    card(0, 0, wide, high, paint("back", "#aaa4c2"))
    card(36, 36, 620, 86, dark)
    write("Modular character", 346, 79, 54, light)
    if clothes_only:
        wardrobe_layout(frame, show, write, dark)
    else:
        show("turn-angle", 346, 130, 900)
        for i, (view, _) in enumerate(VIEWS):
            show("turn-" + view, 850 + i * 262, 60, 640)
            write({"front": "Front", "angle": "3/4 front", "side": "Side", "rear": "3/4 back", "back": "Back"}[view], 850 + i * 262, 722, 28, dark)
        frame("Faces", 2110, 50, 654, 720)
        for i in range(len(LOOKS)):
            show(f"face-{i}", 2222 + i % 3 * 215, 92 + i // 3 * 222, 215)
        frame("Hair", 36, 1225, 2728, 470)
        for i, hair in enumerate(HAIRS):
            show("hair-" + hair, 130 + i % 15 * 181, 1250 + i // 15 * 215, 205)
        frame("The game's own animations", 690, 800, 2074, 380)
        for i, (clip, _) in enumerate(POSES):
            show("pose-" + clip, 830 + i * 256, 822, 345)
        frame("Clothes", 36, 1740, 1700, 784)
        for i, worn in enumerate(CLOTHES):
            show("wear-" + worn[-1], 146 + i % 8 * 211, 1775 + i // 8 * 245, 235)
        frame("Beards and moustaches", 36, 2570, 2728, 244)
        for i, grown in enumerate(FACIAL):
            show("beard-" + "-".join(grown), 146 + i * 193, 2598, 208)
        frame("Hats and extras", 1770, 1740, 994, 784)
        for i, worn in enumerate(EXTRAS):
            show("wear-" + worn[0], 1862 + i % 6 * 164, 1775 + i // 6 * 245, 215)
    stage((wide, high))
    eye = scene.camera
    eye.data.ortho_scale = max(wide, high)
    eye.location, eye.rotation_euler = (wide / 2, -high / 2, 50), (0, 0, 0)
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


# Whole outfits for the wardrobe sheet, each with the colours it is shown in.
HIPPIE = (
    (("top.sunmaxi",), dict(top="#f6e2a0", trim="#5f8c4a")), (("top.tiedye",), dict(band="#7a568f")), (("top.prairie",), dict(top="#7f9fc4", trim="#7a4a52")),
    (("top.peasant",), dict(top="#fbf1dc", trim="#b8443a", accent="#4f7f5a")), (("top.modmini",), dict(top="#e2708a", trim="#fbf5ec")), (("top.patchwork",), dict(top="#5f78a8", trim="#8a3f4a")),
    (("top.crochet",), dict(top="#f4e6c8", accent="#c4553f")), (("top.mandala",), dict(top="#3f7f8a", trim="#efb23a", accent="#d9763c")), (("top.kaftan",), dict(top="#2f8a86", trim="#d9763c", accent="#d9763c")),
    (("top.wrapdress",), dict(top="#c9663f", trim="#5a2f3f", accent="#efb23a")), (("top.hempdress",), dict(top="#ead9b4", accent="#6f8f4a")), (("top.lace",), dict(top="#fbf5ea", trim="#a8763f")),
    (("top.moondress",), dict(top="#3a3566", trim="#d8a748")), (("top.pinafore",), dict(top="#fbf5ec", trim="#c4553f", bottom="#6f7f4a")),
    (("top.fringevest", "bottom.patchbells"), dict(top="#f4e3c4", accent="#9a5f36", trim="#5f3a24", bottom="#4a5f9a")),
    (("top.bellblouse", "bottom.sunskirt"), dict(top="#f4eedd", trim="#d9607a", band="#d9763c", bottom="#3f3f6e")),
    (("top.peacetee", "bottom.cutoffs"), dict(bottom="#6f93c0")), (("top.flowerrobe", "bottom.harem"), dict(accent="#7a568f", trim="#efb23a", bottom="#c98a4a")),
    (("top.smock", "bottom.fringeskirt"), dict(top="#e8b0a0", trim="#a8503f", accent="#a8503f", bottom="#a8703f")),
    (("top.afghan", "bottom.stripeflares"), dict(top="#c4553f", accent="#b8875a", trim="#d9763c", bottom="#5a3a4f")),
)
BOOTS = dict(gogo=dict(shoes="#f4ede0"), platforms=dict(shoes="#c4553f"), fringeboots=dict(shoes="#b9803f"), grannyboots=dict(shoes="#5f3a5a"), chelsea=dict(shoes="#4f7a5a"),
             daisyboots=dict(shoes="#58a6bd", band="#efb23a"), slouchboots=dict(shoes="#a8703f"), combats=dict(shoes="#4a5244"))
SEEN = ("Hippie outfits", 10, 235, 400), ("Hats and headbands", 9, 261, 250), ("Shades, jewels and shawls", 8, 293, 250), ("Hippie boots", 10, 235, 220), ("More clothes", 11, 213, 230), ("More shoes", 9, 261, 210), ("More hats and glasses", 12, 195, 225), ("More things to carry", 9, 261, 230)


def wardrobe_groups():
    """The titles of the wardrobe sheet and what each shows: a list of (picture, parts)."""
    def some(slot, names):
        return [(f"{slot}.{n}", (f"{slot}.{n}",)) for n in names.split()]
    return ([("+".join(parts), parts) for parts, _ in HIPPIE],
            some("hat", "floppy sunhat newsboy crochethat daisychain beadband headwrap butterflies circlet"),
            some("face", "heartshades bigshades daisyshades hoops leafrings petals") + some("extra", "lovebeads peacechain crystal garland choker bangles coinbelt fringebag shawl"),
            some("shoes", "gogo fringeboots moccasins platforms grannyboots chelsea daisyboots patchboots slouchboots combats"),
            some("top", "leaftee flannel raincoat kimono poncho labcoat chef") + some("bottom", "cargo joggers bells wide"),
            some("shoes", "flipflops slides gladiators geta clogs cowboy tallboots hikers maryjanes"),
            some("hat", "cowboy witch tophat toque kasa headband leafcap leafbucket leafcrown slouch") + some("face", "rounds monocle"),
            some("extra", "leafchain toolbelt basket lantern can budjar guitar planter tote"))


def wardrobe(folder, share=(0, 1)):
    """Pictures for the wardrobe sheet; `share` (k, n) draws only every nth from k."""
    folder.mkdir(parents=True, exist_ok=True)
    look = {**looks()["farmer"], "colors": {**looks()["farmer"]["colors"], "hair": "#8a5236"}}
    todo = [(i, *thing) for i, group in enumerate(wardrobe_groups()) for thing in group][share[0]::share[1]]
    girl = ["body.head", "body.arms", "head.round", "nose.button", "eyes.lash", "brows.soft", "mouth.smile", "cheeks.blush"]
    long = {"daisychain", "beadband", "butterflies", "circlet", "headband", "leafcrown", "floppy"}
    needed = [*girl, "hair.long", "hair.tucked", "hair.wavy", "hair.bun", "hair.girlbob", "top.tee", "top.tank", "bottom.cutoffs", "bottom.joggers", "shoes.moccasins"]
    rig = dressed(look, list(dict.fromkeys(needed + [p for _, _, parts in todo for p in parts])))
    pose(rig)
    stage((420, 420), None)
    render = bpy.context.scene.render
    for i, name, parts in todo:
        slot, piece = parts[0].split(".")
        palette_ = {**palette(look["colors"]), **(HIPPIE[[p for p, _ in HIPPIE].index(parts)][1] if i == 0 else {"top": "#fbf5ec", "trim": "#7a568f"} if slot in ("extra", "hat", "face") else BOOTS.get(piece, {}))}
        for made in bpy.data.materials:
            if made.use_nodes and "blend" in made.node_tree.nodes and made.name in palette_:
                made.node_tree.nodes["blend"].inputs["B"].default_value = (*[linear(c) for c in rgb(palette_[made.name])], 1)
        worn, angle = [], 25
        render.resolution_x, render.resolution_y = 420, 420
        if i == 0:
            worn = [*girl, ("hair.long", "hair.wavy", "hair.girlbob", "hair.bun")[[p for p, _ in HIPPIE].index(parts) % 4], "shoes.moccasins"]
            middle, tall = 1.02, 2.2
            render.resolution_x, render.resolution_y = 300, 560
        elif slot == "hat":
            worn = [*girl, "hair.long" if piece in long else "hair.bun" if piece == "headwrap" else "hair.tucked"]
            middle, tall = (1.93, 1.12) if piece in ("witch", "tophat", "toque", "kasa") else (1.83, 0.98)
        elif slot == "face":
            worn, middle, tall = [*girl, "hair.bun"], 1.75, 0.80
        elif slot == "extra":
            held = piece in ("basket", "lantern", "can", "budjar")
            worn = [*girl, "hair.bun", "top.tank", "bottom.joggers"]
            middle, tall = (0.76, 0.80) if held else (1.24, 0.62) if piece in ("lovebeads", "peacechain", "crystal", "garland", "choker", "shawl", "leafchain") else (1.0, 0.95)
            angle = -60 if piece in ("can", "budjar") else 150 if piece in ("guitar",) else 25
            angle = 60 if piece in ("basket", "lantern") else angle
        elif slot == "shoes":
            middle, tall = 0.24, 0.66
        elif slot == "bottom":
            middle, tall = 0.62, 1.05
        else:
            middle, tall = 1.08, 0.98
        for part_ in PARTS:
            if part_ in bpy.data.objects:
                bpy.data.objects[part_].hide_render = part_ not in (*worn, *parts)
        shoot(folder / f"ward-{name}.png", angle, middle, tall)


def wardrobe_layout(frame, show, write, dark):
    y = 190
    for (title, across, step, tall), things in zip(SEEN, wardrobe_groups()):
        rows = -(-len(things) // across)
        frame(title, 36, y, 2378, rows * (tall + 40) + 44)
        for j, (name, parts) in enumerate(things):
            x, top = 36 + 14 + step * (j % across + 0.5), y + 34 + j // across * (tall + 40)
            show("ward-" + name, x, top, tall)
            write(" + ".join(p.split(".")[1] for p in parts), x, top + tall + 14, 21, dark)
        y += rows * (tall + 40) + 44 + 46
    return y


def wardrobe_height():
    return 190 + sum(-(-len(things) // across) * (tall + 40) + 90 for (_, across, _, tall), things in zip(SEEN, wardrobe_groups()))


def main():
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for look in looks().values():
        unknown = set(look["parts"]) - set(PARTS)
        if unknown:
            raise SystemExit(f"cast.json names unknown parts: {sorted(unknown)}")
    if "--closeups" in args:
        folder, *wanted = args[args.index("--closeups") + 1:]
        return closeups(Path(folder), wanted)
    if "--store" in args:
        return make_store()
    if "--player" in args:
        return make_player()
    if "--villagers" in args:
        return make_villagers()
    if "--football" in args:
        return make_football()
    if "--stances" in args:
        return make_stances()
    if "--creator" in args:
        return thumbnails()
    if not {"--only-preview", "--sheet", "--wardrobe"} & set(args):
        make_player()
        make_villagers()
        make_football()
        make_stances()
        make_store()
    if "--sheet" in args:
        folder = Path(args[args.index("--sheet") + 1]).resolve()
        sheet(folder)
        compose(folder, folder / "sheet.png")
    if "--wardrobe" in args:
        folder = Path(args[args.index("--wardrobe") + 1]).resolve()
        wardrobe(folder)
        compose(folder, folder / "wardrobe.png", True)
    for flag in ("--preview", "--only-preview"):
        if flag in args:
            folder, *wanted = [a for a in args[args.index(flag) + 1:] if not a.startswith("--")]
            preview(Path(folder), wanted)


main()
