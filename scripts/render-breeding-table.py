"""The breeding table seen from where the farmer stands, made the way the football television is:
modelled here and rendered in Cycles, not shown as a game model.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-breeding-table.py -- <what>

`look <file.png>` draws one picture of the whole table set out, to judge it by. `wide` and `tall`
draw the table for each shape of window, and what fills its boxes and dishes, into
`assets/farm/breeding`, with where everything is on it in `<kind>.json`. `pieces` draws what
`bench.js` moves about on either: the plants, the bell, its cloth and the brush. `room` makes the
simpler model that stands in the greenhouse. Metres, z up, the front of the table toward -y, and
the top of it at z = 0.
"""
import json
import math
import random
import sys
from pathlib import Path

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Matrix, Vector

ARGS = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
TAU = math.tau

OUT = Path(__file__).resolve().parents[1] / "assets/farm"
AWAY = 5.6
PITCH = math.radians(17)
STAND = (0.0, 0.05)
SHELF = 0.533
KINDS = ("kelp", "shell", "egg", "flowers", "glass")


class Set:
    """Where things stand for one shape of window: a wide one, or an upright one where the table
    is narrower and deeper, and the little pots stand in two rows."""

    def __init__(self, tall):
        self.tall = tall
        self.size, self.across, self.sight = ((1000, 1778), 1.32, 0.02) if tall else ((2000, 1500), 2.6, 0.12)
        self.half = 0.62 if tall else 0.98
        self.front = -0.60 if tall else -0.42
        self.pots = [(-0.365, 0.05), (0.365, 0.05)] if tall else [(-0.62, 0.03), (0.62, 0.03)]
        self.dishes = [(-0.115, -0.255), (0.115, -0.255)] if tall else [(-0.125, -0.27), (0.125, -0.27)]
        self.boxes = ([((i - 2) * 0.205, -0.475) for i in range(5)] if tall
                      else [(-0.79, -0.29), (-0.585, -0.29), (-0.38, -0.29), (0.38, -0.29), (0.585, -0.29)])
        # On the narrow table the dishes stand on a step, clear of the boxes in front.
        self.step = 0.045 if tall else 0
        self.brush = (0.30, -0.27) if tall else (0.80, -0.28)
        self.shelf = ([((i - 2.5) * 0.17, 0.315, SHELF) for i in range(6)] + [((i - 2) * 0.17, 0.375, SHELF + 0.17) for i in range(5)]
                      if tall else [((i - 5) * 0.166, 0.335, SHELF) for i in range(11)])


# In a game model there are far fewer sides to things.
ROOM = ARGS[:1] == ["room"]

# Leaf, bud# Leaf, bud and hair colours, then how tall, how full, and how many heads.
STRAINS = {
    "blue_dream": ("5C8F52", "A9C9A2", "E9A24A", 1.00, 1.0, 7),
    "acapulco_gold": ("6E8A2F", "D99A2B", "F0C36A", 0.95, 1.0, 7),
    "purple_haze": ("3F6B46", "8A4FB0", "F0A35A", 1.05, 0.9, 6),
    "sour_diesel": ("6FA03A", "C6D24A", "E98B32", 1.05, 0.9, 7),
    "strawberry_cough": ("4E7F3C", "C44A66", "F2B36B", 0.95, 1.0, 7),
    "og_kush": ("3F7A4A", "7FB26A", "E0762F", 0.88, 1.15, 6),
    "cedar_haze": ("6D9455", "C9CFA0", "D98A3C", 1.08, 0.85, 7),
    "hang_krarok": ("5E8F2E", "E07B2A", "F6CF6A", 1.0, 0.95, 7),
    "pale_laurel": ("7FA37A", "EDF1DC", "D9B25E", 1.0, 1.05, 8),
    "teal_lantern": ("1F7F78", "5FD0BF", "F3D27A", 1.0, 1.05, 8),
    "honey_crown": ("8A8A2A", "F2B21F", "FFE08A", 0.98, 1.15, 8),
    "lemon_grove": ("7FB02F", "F1E23A", "F59B2D", 1.05, 1.0, 8),
    "ember_marigold": ("6A5A22", "EE6A16", "FFC04D", 1.0, 1.15, 8),
    "orchid_dusk": ("4B4468", "CF63B4", "FFD0A0", 1.05, 1.05, 8),
    "firecracker": ("2F6A38", "E8321C", "FFD84A", 1.0, 1.1, 9),
    "glacier": ("5F93A8", "BFE4F5", "8FC4F0", 1.02, 1.1, 8),
    "royal_violet": ("3A2A78", "7A3BEA", "F4C95A", 1.05, 1.2, 9),
    "midnight_indigo": ("1C2458", "3446D8", "BFD0FF", 1.05, 1.2, 9),
    "ruby_thistle": ("33432F", "C3124F", "FF9FB0", 1.05, 1.2, 9),
}


def linear(hexed):
    parts = [int(hexed[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in parts)


class Nodes:
    """A material by its nodes."""

    def __init__(self, name):
        self.made = bpy.data.materials.new(name)
        self.made.use_nodes = True
        self.tree = self.made.node_tree
        self.shader = self.tree.nodes["Principled BSDF"]

    def add(self, kind, **values):
        node = self.tree.nodes.new(kind)
        for key, value in values.items():
            if key in node.inputs:
                node.inputs[key].default_value = value
            else:
                setattr(node, key, value)
        return node

    def link(self, a, out, b, into):
        self.tree.links.new(a.outputs[out], b.inputs[into])

    def set(self, **values):
        for key, value in values.items():
            self.shader.inputs[key.replace("_", " ")].default_value = value
        return self

    def ramp(self, stops):
        node = self.add("ShaderNodeValToRGB")
        while len(node.color_ramp.elements) < len(stops):
            node.color_ramp.elements.new(0.5)
        for element, (at, colour) in zip(node.color_ramp.elements, stops):
            element.position = at
            element.color = (*linear(colour), 1)
        return node

    def bump(self, node, out, strength, distance):
        bump = self.add("ShaderNodeBump", Strength=strength, Distance=distance)
        self.link(node, out, bump, "Height")
        self.link(bump, "Normal", self.shader, "Normal")


def wood(name, dark, middle, light, along="X", rough=0.42, coat=0.25):
    n = Nodes(name)
    where, info = n.add("ShaderNodeTexCoord"), n.add("ShaderNodeObjectInfo")
    shift = n.add("ShaderNodeVectorMath", operation="SCALE")
    shift.inputs["Scale"].default_value = 37.0
    n.link(info, "Random", shift, 0)
    move = n.add("ShaderNodeVectorMath", operation="ADD")
    n.link(where, "Object", move, 0)
    n.link(shift, 0, move, 1)
    stretch = n.add("ShaderNodeMapping")
    stretch.inputs["Scale"].default_value = {"X": (1.1, 11, 11), "Y": (11, 1.1, 11), "Z": (11, 11, 1.1)}[along]
    n.link(move, 0, stretch, "Vector")
    grain = n.add("ShaderNodeTexNoise", Scale=2.4, Detail=9, Roughness=0.62, Distortion=0.9)
    n.link(stretch, 0, grain, "Vector")
    paint = n.ramp([(0.28, dark), (0.5, middle), (0.74, light)])
    n.link(grain, 0, paint, 0)
    fine = n.add("ShaderNodeTexNoise", Scale=14, Detail=6, Roughness=0.7)
    n.link(stretch, 0, fine, "Vector")
    mix = n.add("ShaderNodeMix", data_type="RGBA", blend_type="MULTIPLY")
    mix.inputs[0].default_value = 0.35
    n.link(paint, 0, mix, 6)
    lines = n.ramp([(0.35, "8A7A6A"), (0.6, "FFFFFF")])
    n.link(fine, 0, lines, 0)
    n.link(lines, 0, mix, 7)
    n.link(mix, 2, n.shader, "Base Color")
    n.set(Roughness=rough, Coat_Weight=coat, Coat_Roughness=0.25)
    n.bump(fine, 0, 0.16, 0.002)
    return n.made


def mottled(name, dark, light, rough, scale=9.0, strength=0.12, **more):
    n = Nodes(name)
    where = n.add("ShaderNodeTexCoord")
    noise = n.add("ShaderNodeTexNoise", Scale=scale, Detail=8, Roughness=0.65)
    n.link(where, "Object", noise, "Vector")
    paint = n.ramp([(0.3, dark), (0.7, light)])
    n.link(noise, 0, paint, 0)
    n.link(paint, 0, n.shader, "Base Color")
    grit = n.add("ShaderNodeTexNoise", Scale=scale * 18, Detail=4)
    n.link(where, "Object", grit, "Vector")
    n.bump(grit, 0, strength, 0.002)
    return n.set(Roughness=rough, **more).made


def plain(name, colour, rough=0.5, **more):
    return Nodes(name).set(Base_Color=(*linear(colour), 1), Roughness=rough, **more).made


def place(made, look=None, at=(0, 0, 0), smooth=True):
    bpy.context.collection.objects.link(made)
    made.location = at
    if look:
        made.data.materials.append(look)
    if smooth and made.type == "MESH":
        made.data.shade_smooth()
    return made


def mesh_of(name, points, faces):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([tuple(p) for p in points], [], faces)
    mesh.update()
    return bpy.data.objects.new(name, mesh)


def board(at, size, look, round_=0.008, turn=0.0):
    """A block with soft edges."""
    x, y, z = (s / 2 for s in size)
    points = [(a * x, b * y, c * z) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    made = place(mesh_of("board", points, faces), look, at)
    made.rotation_euler.z = turn
    soft = made.modifiers.new("soft", "BEVEL")
    soft.width, soft.segments = min(round_, min(size) * 0.45), 1 if ROOM else 4
    made.modifiers.new("even", "WEIGHTED_NORMAL").keep_sharp = True
    return made


def turned(profile, look, at=(0, 0, 0), sides=96, thick=0.0, folds=None):
    """Something round about the upright: (height, radius) up its side, softened between."""
    sides = min(sides, 22) if ROOM else sides
    points, faces = [], []
    for z, r in profile:
        for i in range(sides):
            a = TAU * i / sides
            points.append((math.cos(a) * r, math.sin(a) * r, z))
    for ring in range(len(profile) - 1):
        for i in range(sides):
            j = (i + 1) % sides
            faces.append((ring * sides + i, ring * sides + j, (ring + 1) * sides + j, (ring + 1) * sides + i))
    made = place(mesh_of("turned", points, faces), look, at)
    if thick:
        made.modifiers.new("thick", "SOLIDIFY").thickness = thick
    return made


def curve_profile(points, steps=8):
    """Runs a smooth line through (height, radius) points."""
    steps = min(steps, 2) if ROOM else steps
    out = []
    ends = [points[0], *points, points[-1]]
    for a, b, c, d in zip(ends, ends[1:], ends[2:], ends[3:]):
        for step in range(steps):
            t = step / steps
            out.append(tuple(
                0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t
                       + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t**3) for k in (0, 1)))
    return out + [points[-1]]


BALLS = {}


def ball(at, radius, look, stretch=(1, 1, 1), sides=24):
    mesh = BALLS.get((look.name, sides))
    if not mesh:
        bpy.ops.mesh.primitive_uv_sphere_add(segments=sides, ring_count=sides // 2, radius=1)
        mesh = BALLS[(look.name, sides)] = bpy.context.object.data
        bpy.data.objects.remove(bpy.context.object)
        mesh.materials.append(look)
        mesh.shade_smooth()
    made = bpy.data.objects.new("ball", mesh)
    bpy.context.collection.objects.link(made)
    made.location, made.scale = at, [radius * s for s in stretch]
    return made


def cord(points, radius, look, thin=1.0):
    curve = bpy.data.curves.new("cord", "CURVE")
    curve.dimensions, curve.bevel_depth, curve.bevel_resolution, curve.resolution_u = "3D", radius, 4, 10
    spline = curve.splines.new("BEZIER")
    spline.bezier_points.add(len(points) - 1)
    for i, (knot, point) in enumerate(zip(spline.bezier_points, points)):
        knot.co = point
        knot.handle_left_type = knot.handle_right_type = "AUTO"
        knot.radius = 1 + (thin - 1) * i / max(1, len(points) - 1)
    curve.materials.append(look)
    made = bpy.data.objects.new("cord", curve)
    bpy.context.collection.objects.link(made)
    return made


# ---------------------------------------------------------------------------
# Plants.


def leaflet(length, wide, teeth=9):
    """One saw-edged blade along +x, folded at its rib and drooping to the tip."""
    points, faces = [], []
    steps = teeth * 2
    for i in range(steps + 1):
        t = i / steps
        w = wide * (math.sin(math.pi * t**0.72) ** 0.9) * (1.0 if i % 2 else 0.76)
        drop = -0.30 * length * t * t
        points += [(t * length, -w, drop + w * 0.35), (t * length, 0, drop), (t * length, w, drop + w * 0.35)]
    for i in range(steps):
        a = i * 3
        faces += [(a, a + 3, a + 4, a + 1), (a + 1, a + 4, a + 5, a + 2)]
    return points, faces


def fan_leaf(blades=7, size=0.11):
    points, faces = [], []
    for i in range(blades):
        turn = (i - (blades - 1) / 2) * (2.3 / blades * 0.95)
        far = size * (1 - 0.13 * abs(i - (blades - 1) / 2))
        spot, sides = leaflet(far, far * 0.105)
        base = len(points)
        points += [(x * math.cos(turn) - y * math.sin(turn), x * math.sin(turn) + y * math.cos(turn), z) for x, y, z in spot]
        faces += [tuple(base + k for k in face) for face in sides]
    mesh = mesh_of("fan", points, faces).data
    mesh.shade_smooth()
    return mesh


def leaf_paint(name, colour):
    n = Nodes(name)
    info = n.add("ShaderNodeObjectInfo")
    base = linear(colour)
    paint = n.add("ShaderNodeHueSaturation", Color=(*base, 1))
    spread = n.add("ShaderNodeMapRange")
    spread.inputs["To Min"].default_value, spread.inputs["To Max"].default_value = 0.72, 1.35
    n.link(info, "Random", spread, 0)
    n.link(spread, 0, paint, "Value")
    n.link(paint, 0, n.shader, "Base Color")
    n.link(paint, 0, n.shader, "Subsurface Radius")
    return n.set(Roughness=0.5, Subsurface_Weight=0.18, Subsurface_Scale=0.01, Coat_Weight=0.08).made


def bud_paint(name, colour, leaf):
    """Waxy scales, each a little its own colour, frosted at the tips."""
    n = Nodes(name)
    info, where = n.add("ShaderNodeObjectInfo"), n.add("ShaderNodeTexCoord")
    paint = n.add("ShaderNodeHueSaturation", Color=(*linear(colour), 1))
    for out, low, high in (("Value", 0.62, 1.3), ("Hue", 0.475, 0.525)):
        spread = n.add("ShaderNodeMapRange")
        spread.inputs["To Min"].default_value, spread.inputs["To Max"].default_value = low, high
        n.link(info, "Random", spread, 0)
        n.link(spread, 0, paint, out)
    frost = n.add("ShaderNodeTexVoronoi", Scale=9.0)
    n.link(where, "Object", frost, "Vector")
    dots = n.add("ShaderNodeValToRGB")
    dots.color_ramp.elements[0].position, dots.color_ramp.elements[1].position = 0.12, 0.3
    dots.color_ramp.elements[0].color, dots.color_ramp.elements[1].color = (0.5, 0.5, 0.5, 1), (0, 0, 0, 1)
    n.link(frost, "Distance", dots, 0)
    # Green where each scale comes out of the head.
    apart, foot = n.add("ShaderNodeSeparateXYZ"), n.add("ShaderNodeMapRange")
    n.link(where, "Object", apart, 0)
    n.link(apart, "Z", foot, 0)
    foot.inputs["From Max"].default_value, foot.inputs["To Min"].default_value, foot.inputs["To Max"].default_value = 0.75, 0.7, 0.0
    base = n.add("ShaderNodeMix", data_type="RGBA")
    n.link(foot, 0, base, 0)
    n.link(paint, 0, base, 6)
    base.inputs[7].default_value = (*linear(leaf), 1)
    mix = n.add("ShaderNodeMix", data_type="RGBA")
    n.link(dots, 0, mix, 0)
    n.link(base, 2, mix, 6)
    mix.inputs[7].default_value = (0.95, 0.96, 0.92, 1)
    n.link(mix, 2, n.shader, "Base Color")
    return n.set(Roughness=0.42, Subsurface_Weight=0.3, Subsurface_Scale=0.006, Sheen_Weight=0.25).made


def plant(name, at, size=1.0, seed=3):
    """One strain in flower, its stem coming up at `at`."""
    leaf, bud, hair, tall, full, heads = STRAINS[name]
    rng = random.Random(f"{name}{seed}")
    root = place(bpy.data.objects.new("plant", None), at=at)
    root.scale = (size,) * 3
    green, waxy = leaf_paint(f"{name} leaf", leaf), bud_paint(f"{name} bud", bud, leaf)
    sugar = leaf_paint(f"{name} sugar", leaf)
    fibre = plain(f"{name} hair", hair, 0.5, Subsurface_Weight=0.2, Subsurface_Scale=0.003)
    stalk = plain(f"{name} stem", "6E7F3E", 0.6)
    big, small, spike = fan_leaf(7, 0.135), fan_leaf(5, 0.085), mesh_of("spike", *leaflet(0.05, 0.0062, 6)).data
    for mesh, look in ((big, green), (small, green), (spike, sugar)):
        mesh.materials.append(look)
        mesh.shade_smooth()
    scale = turned(curve_profile([(0, 0.0004), (0.1, 0.42), (0.42, 0.56), (0.8, 0.34), (1.25, 0.12), (1.6, 0.004)], 4), waxy, sides=16)
    scale_mesh = scale.data
    bpy.data.objects.remove(scale)

    def put(mesh, spot, way, grow, roll=0.0):
        made = bpy.data.objects.new(mesh.name, mesh)
        bpy.context.collection.objects.link(made)
        made.parent = root
        turn = way.to_track_quat("X" if mesh is not scale_mesh else "Z", "Z" if mesh is not scale_mesh else "Y")
        made.matrix_local = Matrix.Translation(spot) @ turn.to_matrix().to_4x4() @ Matrix.Rotation(roll, 4, "X" if mesh is not scale_mesh else "Z") @ Matrix.Diagonal((grow, grow, grow, 1))

    def strand(points, radius, look, thin):
        cord(points, radius, look, thin).parent = root

    def head(foot, way, long, wide):
        """A flower head: scales wound up it, hairs and little leaves between them."""
        way = way.normalized()
        side = way.orthogonal().normalized()
        across = way.cross(side)
        count = int(210 * full * (long / 0.15) ** 0.8)
        for i in range(count):
            t = (i + 0.5) / count
            turn = i * 2.39996
            girth = wide * (math.sin(math.pi * min(1, 0.12 + 0.88 * t) ** 0.75) ** 0.72) * rng.uniform(0.86, 1.1)
            out = side * math.cos(turn) + across * math.sin(turn)
            spot = foot + way * (long * t) + out * girth * 0.72
            lean = (out * (1.15 - 0.95 * t) + way * (0.5 + 0.9 * t)).normalized()
            put(scale_mesh, spot, lean, rng.uniform(0.0100, 0.0140) * (1 - 0.25 * t), rng.uniform(0, 6))
            if i % 4 == 0:
                tip = spot + lean * 0.017
                bend = out * rng.uniform(0.006, 0.013) + way * rng.uniform(0.0, 0.012) + across * rng.uniform(-0.007, 0.007)
                strand([tip, tip + lean * 0.006 + bend * 0.5, tip + lean * 0.007 + bend], 0.0007, fibre, 0.4)
            if i % 8 == 2 and t < 0.9:
                put(spike, spot, (out + way * rng.uniform(0.2, 0.9)).normalized(), rng.uniform(0.8, 1.25), rng.uniform(-0.4, 0.4))

    height = 0.40 * tall
    lean = Vector((rng.uniform(-0.02, 0.02), rng.uniform(-0.01, 0.01), 0))
    strand([Vector((0, 0, -0.02)), lean * 0.5 + Vector((0, 0, height * 0.5)), lean + Vector((0, 0, height * 0.75))], 0.0085, stalk, 0.55)
    head(lean + Vector((0, 0, height * 0.62)), Vector((lean.x, lean.y, 1)), 0.175 * tall, 0.036 * full)
    for i in range(heads - 1):
        turn = i * 2.39996 + 0.6
        low = 0.20 + 0.42 * (i / max(1, heads - 2))
        out = Vector((math.cos(turn), math.sin(turn), 0))
        reach = 0.135 * (1.15 - 0.75 * low)
        start = lean * low + Vector((0, 0, height * low))
        end = start + out * reach + Vector((0, 0, 0.075))
        strand([start, start + out * reach * 0.6 + Vector((0, 0, 0.02)), end], 0.0046, stalk, 0.7)
        head(end - Vector((0, 0, 0.012)), out * 0.25 + Vector((0, 0, 1)), rng.uniform(0.085, 0.11), 0.026 * full)
        put(small, end, (out + Vector((0, 0, 0.1))).normalized(), rng.uniform(0.85, 1.1), rng.uniform(-0.3, 0.3))
    for i in range(20):
        turn = i * 2.39996
        up = 0.08 + 0.66 * i / 19
        out = Vector((math.cos(turn), math.sin(turn), 0))
        start = lean * up + Vector((0, 0, height * up))
        end = start + out * (0.055 - 0.02 * up) + Vector((0, 0, 0.022))
        strand([start, end], 0.0022, stalk, 0.8)
        put(big if i < 13 else small, end, (out + Vector((0, 0, rng.uniform(-0.1, 0.35)))).normalized(), rng.uniform(0.85, 1.12), rng.uniform(-0.3, 0.3))
    return root


# ---------------------------------------------------------------------------
# The table and what is on it.


class Looks:
    def __init__(self):
        self.oak = wood("oak", "7A4A22", "A86F38", "C98F52")
        self.oak_deep = wood("deep oak", "5A3216", "83501F", "A06A34")
        self.walnut = wood("walnut", "2E1810", "4A2A1B", "6B4028", rough=0.36, coat=0.4)
        self.walnut_up = wood("upright walnut", "2E1810", "4A2A1B", "6B4028", along="Z", rough=0.36, coat=0.4)
        self.clay = mottled("clay", "9A4A2B", "C46F45", 0.82, 7, 0.22)
        self.soil = mottled("soil", "1A100A", "3A2616", 0.95, 30, 0.8)
        self.brass = mottled("brass", "B07A2C", "D9A94E", 0.24, 5, 0.03, Metallic=1.0)
        self.paper = mottled("paper", "E6D8B8", "F4EAD2", 0.85, 12, 0.1)
        self.paint = mottled("teal paint", "1F5650", "2F746B", 0.45, 14, 0.12, Coat_Weight=0.2)
        self.glass = Nodes("glass").set(Base_Color=(0.96, 1.0, 0.985, 1), Roughness=0.0, IOR=1.45, Transmission_Weight=1.0).made
        self.ink = plain("ink", "4A3322", 0.8)


def soil(at, radius, looks, rng):
    disc = turned([(0, 0.0005), (0.004, radius * 0.5), (0, radius)], looks.soil, at)
    if ROOM:
        return
    disc.modifiers.new("fine", "SUBSURF").render_levels = 1
    for _ in range(int(9000 * radius * radius + 14)):
        a, r = rng.uniform(0, TAU), radius * math.sqrt(rng.random()) * 0.96
        size = rng.uniform(0.0025, 0.0065) * min(1, radius / 0.09 + 0.3)
        ball((at[0] + math.cos(a) * r, at[1] + math.sin(a) * r, at[2] + size * 0.4), size, looks.soil,
             (rng.uniform(0.7, 1.3), rng.uniform(0.7, 1.3), rng.uniform(0.6, 1)), 8)


def pot(at, size, looks, rng, saucer=True):
    x, y, z = at
    s = size
    if saucer:
        turned(curve_profile([(0.0, 0.10 * s), (0.004 * s, 0.128 * s), (0.02 * s, 0.146 * s), (0.028 * s, 0.150 * s), (0.029 * s, 0.144 * s),
                              (0.014 * s, 0.126 * s), (0.012 * s, 0.0005)], 5), looks.clay, at)
    foot = z + (0.013 * s if saucer else 0)
    side = [(0, 0.0005), (0.0, 0.090), (0.004, 0.096), (0.05, 0.107), (0.128, 0.126), (0.130, 0.128), (0.1305, 0.141), (0.136, 0.146),
            (0.175, 0.151), (0.182, 0.149), (0.185, 0.142), (0.182, 0.134), (0.168, 0.131), (0.15, 0.129)]
    turned([(h * s, r * s) for h, r in side], looks.clay, (x, y, foot)).modifiers.new("soft", "SUBSURF").render_levels = 0 if ROOM else 2
    soil((x, y, foot + 0.158 * s), 0.131 * s, looks, rng)
    return foot + 0.16 * s


def drawer(x, y, z, wide, high, looks, label=True):
    board((x, y, z), (wide, 0.022, high), looks.oak, 0.006)
    if label:
        board((x, y - 0.0115, z + high * 0.17), (wide * 0.58, 0.003, high * 0.40), looks.brass, 0.0012)
        board((x, y - 0.0128, z + high * 0.17), (wide * 0.50, 0.003, high * 0.30), looks.paper, 0.0005)
        for line in range(2):
            board((x - wide * 0.02 * line, y - 0.0146, z + high * (0.21 - 0.09 * line)), (wide * (0.36 - 0.08 * line), 0.0004, 0.0022), looks.ink, 0.0001)
    knob = turned(curve_profile([(0, 0.004), (0.006, 0.004), (0.010, 0.009), (0.016, 0.0095), (0.020, 0.006), (0.021, 0.0004)], 4), looks.brass,
                  (x, y - 0.010, z - high * 0.24), 32)
    knob.rotation_euler.x = math.pi / 2


def workbench(looks, rng, spots):
    # Boards, a breath apart.
    half, front = spots.half, spots.front
    boards = round((0.42 - front) / 0.168)
    for i in range(boards):
        board((0, front + (i + 0.5) * 0.168, -0.022), (half * 2, 0.1665, 0.044), looks.oak, 0.007)
    board((0, front + 0.045, -0.105), (half * 2 - 0.16, 0.03, 0.12), looks.oak_deep, 0.006)
    drawers = 2 if spots.tall else 3
    wide = (half * 2 - 0.205) / drawers
    for i in range(drawers):
        drawer((i - (drawers - 1) / 2) * wide, front + 0.026, -0.105, wide - 0.045, 0.094, looks, label=False)
    for x in (0.065 - half, half - 0.065):
        for y in (front + 0.06, 0.34) if ROOM else (front + 0.06,):
            board((x, y, -0.105), (0.085, 0.085, 0.13), looks.walnut_up, 0.008)
            turned(curve_profile([(-0.17, 0.041), (-0.19, 0.026), (-0.21, 0.036), (-0.30, 0.040), (-0.5, 0.026), (-0.86, 0.03)]), looks.walnut_up, (x, y, 0))
    # The seed cabinet, three rows of drawers, with a shelf along its top.
    columns = 5 if spots.tall else 8
    board((0, 0.365, 0.2535), (columns * 0.227 + 0.044, 0.13, 0.507), looks.walnut, 0.008)
    for row in range(3):
        for i in range(columns):
            drawer((i - (columns - 1) / 2) * 0.227, 0.297, 0.095 + row * 0.158, 0.208, 0.138, looks)
    board((0, 0.345, 0.5205), (half * 2, 0.215, 0.025), looks.paint, 0.009)
    if spots.tall:
        board((0, 0.395, 0.6805), (0.95, 0.12, 0.018), looks.paint, 0.006)
        for x in (-0.46, 0.46):
            board((x, 0.40, 0.601), (0.018, 0.1, 0.141), looks.walnut_up, 0.004)
    for at in spots.shelf:
        pot((at[0], at[1], at[2] - (0.013 if at[2] > SHELF else 0)), 0.27, looks, rng, saucer=False)
    # The stand for the bell.
    turned(curve_profile([(0, 0.0005), (0, 0.195), (0.006, 0.205), (0.022, 0.207), (0.030, 0.198), (0.034, 0.192), (0.044, 0.190), (0.050, 0.184), (0.051, 0.0005)], 6),
           looks.walnut, (*STAND, 0))
    turned([(0.0505, 0.150), (0.055, 0.151), (0.055, 0.178), (0.0505, 0.179)], looks.brass, (*STAND, 0))
    soil((*STAND, 0.050), 0.115, looks, rng)
    for x, y in spots.dishes:
        turned(curve_profile([(0, 0.0005), (0, 0.045), (0.004, 0.052), (0.012, 0.070), (0.026, 0.088), (0.029, 0.090), (0.029, 0.086), (0.016, 0.066), (0.008, 0.045), (0.007, 0.0005)], 6),
               looks.brass, (x, y, spots.step))
    if spots.step:
        board((0, spots.dishes[0][1], spots.step / 2), (0.46, 0.17, spots.step), looks.walnut, 0.006)
    for x, y in spots.boxes:
        board((x, y, 0.006), (0.165, 0.135, 0.012), looks.walnut, 0.003)
        for side in (-1, 1):
            board((x, y + side * 0.063, 0.024), (0.178, 0.011, 0.048), looks.oak_deep, 0.003)
            board((x + side * 0.083, y, 0.022), (0.011, 0.118, 0.042), looks.oak_deep, 0.003)


def bell(looks, lift=0.0):
    x, y = STAND
    z = 0.056 + lift
    side = curve_profile([(0, 0.163), (0.02, 0.162), (0.26, 0.162), (0.335, 0.148), (0.39, 0.112), (0.42, 0.058), (0.428, 0.0005)], 10)
    turned(side, looks.glass, (x, y, z), 128, 0.0035)
    turned(curve_profile([(0, 0.158), (0.0, 0.170), (0.006, 0.172), (0.012, 0.169), (0.013, 0.164)], 4), looks.brass, (x, y, z - 0.002))
    turned(curve_profile([(0, 0.036), (0.006, 0.034), (0.012, 0.014), (0.024, 0.011), (0.034, 0.019), (0.046, 0.024), (0.060, 0.018), (0.067, 0.0005)], 6), looks.brass, (x, y, z + 0.425), 48)


def linen(looks):
    """Dropped over the bell and left to hang."""
    n = Nodes("linen")
    where = n.add("ShaderNodeTexCoord")
    weave = n.add("ShaderNodeTexWave", Scale=70.0, Distortion=1.2, Detail=2.0)
    n.link(where, "UV", weave, "Vector")
    n.bump(weave, 0, 0.12, 0.001)
    apart = n.add("ShaderNodeSeparateXYZ")
    n.link(where, "UV", apart, 0)
    near = None
    for axis in "XY":
        edge = n.add("ShaderNodeMath", operation="PINGPONG")
        edge.inputs[1].default_value = 0.5
        n.link(apart, axis, edge, 0)
        if near:
            least = n.add("ShaderNodeMath", operation="MINIMUM")
            n.link(near, 0, least, 0)
            n.link(edge, 0, least, 1)
            near = least
        else:
            near = edge
    paint = n.ramp([(0.0, "E9DEC6"), (0.045, "2F746B"), (0.075, "E9DEC6"), (0.09, "2F746B"), (0.10, "E9DEC6")])
    paint.color_ramp.interpolation = "CONSTANT"
    n.link(near, 0, paint, 0)
    n.link(paint, 0, n.shader, "Base Color")
    n.set(Roughness=0.9, Sheen_Weight=0.4, Subsurface_Weight=0.1, Subsurface_Scale=0.004)
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=110, y_subdivisions=110, size=0.80, location=(*STAND, 0.60), rotation=(0, 0, 0.62))
    made = bpy.context.object
    made.data.materials.append(n.made)
    made.data.shade_smooth()
    hard = []
    x, y = STAND
    hard.append(turned(curve_profile([(0.0, 0.21), (0.05, 0.205), (0.06, 0.172), (0.32, 0.170), (0.40, 0.152), (0.455, 0.112), (0.485, 0.05), (0.53, 0.03), (0.555, 0.016), (0.56, 0.0005)], 4), looks.oak, (x, y, 0), 64))
    bpy.ops.mesh.primitive_plane_add(size=4, location=(0, 0, 0.001))
    hard.append(bpy.context.object)
    for each in hard:
        each.modifiers.new("hit", "COLLISION")
        each.collision.thickness_outer = 0.004
        each.collision.cloth_friction = 12
    drape = made.modifiers.new("drape", "CLOTH")
    drape.settings.quality, drape.settings.mass = 8, 0.25
    drape.settings.tension_stiffness = drape.settings.compression_stiffness = 14
    drape.settings.bending_stiffness = 0.6
    drape.collision_settings.use_self_collision = True
    drape.collision_settings.self_distance_min = 0.003
    drape.collision_settings.distance_min = 0.004
    drape.point_cache.frame_end = 90
    scene = bpy.context.scene
    scene.frame_end = 90
    for frame in range(1, 91):
        scene.frame_set(frame)
    settled = bpy.data.meshes.new_from_object(made.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    made.modifiers.clear()
    made.data = settled
    for each in hard:
        bpy.data.objects.remove(each)
    made.modifiers.new("thick", "SOLIDIFY").thickness = 0.0018
    made.modifiers.new("fine", "SUBSURF").render_levels = 1
    return made


# What can be mixed in, each lying at `at`.


def kelp(at, size, rng):
    look = mottled("kelp", "2B3A12", "66752A", 0.3, 20, 0.15, Coat_Weight=0.5, Subsurface_Weight=0.2, Subsurface_Scale=0.004)
    for i in range(9):
        turn, long = i * 2.4 + 0.3, rng.uniform(0.075, 0.105)
        points, faces = [], []
        for step in range(29):
            t = step / 28
            along = (t - 0.5) * long
            ruffle = math.sin(t * 26 + i) * 0.0028
            up = 0.010 + i * 0.0038 + math.sin(t * math.pi) * 0.022 + ruffle * 0.6
            wide = 0.0105 * math.sin(math.pi * (0.08 + 0.9 * t)) ** 0.6
            bend = math.sin(t * 4 + i) * 0.010
            for side in (-1, -0.4, 0.4, 1):
                points.append((along, bend + side * wide, up + abs(side) * ruffle * side))
        for step in range(28):
            for k in range(3):
                a = step * 4 + k
                faces.append((a, a + 1, a + 5, a + 4))
        made = place(mesh_of("kelp", points, faces), look, at)
        made.rotation_euler.z, made.scale = turn, (size,) * 3
        made.modifiers.new("thick", "SOLIDIFY").thickness = 0.0009
        made.modifiers.new("fine", "SUBSURF").render_levels = 1


def shell(at, size, turn=0.0, lean=0.35):
    n = Nodes("shell")
    where = n.add("ShaderNodeUVMap")
    apart = n.add("ShaderNodeSeparateXYZ")
    n.link(where, 0, apart, 0)
    paint = n.ramp([(0.0, "F6E9DA"), (0.35, "E9A88E"), (0.5, "F7E3D0"), (0.68, "D9836A"), (0.82, "F9EADB"), (1.0, "E8B39A")])
    n.link(apart, "Y", paint, 0)
    n.link(paint, 0, n.shader, "Base Color")
    n.set(Roughness=0.32, Coat_Weight=0.4, Subsurface_Weight=0.15, Subsurface_Scale=0.004)
    points, faces, spots = [], [], []
    ribs, rows = 13, 18
    sides = ribs * 8
    for row in range(rows + 1):
        r = row / rows
        for i in range(sides + 1):
            t = i / sides
            a = math.radians(-72 + 144 * t)
            rib = 0.5 + 0.5 * math.cos(t * ribs * TAU)
            far = 0.062 * r * (1 - 0.12 * abs(2 * t - 1) ** 3) * (1 + 0.035 * rib * r)
            dome = 0.024 * math.sin(math.pi * min(1, 0.18 + r * 0.82)) * (1 - 0.65 * (2 * t - 1) ** 2)
            points.append((math.sin(a) * far, math.cos(a) * far, dome + rib * 0.0032 * r + 0.002))
            spots.append((t, r))
    for row in range(rows):
        for i in range(sides):
            a = row * (sides + 1) + i
            faces.append((a, a + 1, a + sides + 2, a + sides + 1))
    made = mesh_of("shell", points, faces)
    layer = made.data.uv_layers.new()
    for loop in made.data.loops:
        layer.data[loop.index].uv = spots[loop.vertex_index]
    place(made, n.made, at)
    made.modifiers.new("thick", "SOLIDIFY").thickness = 0.002
    made.rotation_euler, made.scale = (lean, 0, turn), (size,) * 3


def egg(at, size, tilt=(0.0, 0.0, 0.0)):
    look = mottled("eggshell", "D9A87A", "EBC49C", 0.5, 16, 0.05, Subsurface_Weight=0.2, Subsurface_Scale=0.01)
    shape = [(0.031 - 0.031 * math.cos(a), 0.0232 * math.sin(a) * (1.0 + 0.13 * math.cos(a))) for a in (math.pi * i / 28 for i in range(29))]
    made = turned([(h, max(r, 0.0003)) for h, r in shape], look, at, 64)
    made.rotation_euler, made.scale = tilt, (size,) * 3


def daisies(at, size, rng, count=7):
    white, eye = plain("petal", "FBF7EC", 0.55, Subsurface_Weight=0.25, Subsurface_Scale=0.004), mottled("eye", "D98E12", "F4BE2C", 0.8, 60, 0.9)
    green = plain("flower stem", "5F8A3A", 0.6)
    points, faces = [], []
    for step in range(9):
        t = step / 8
        wide = 0.0042 * math.sin(math.pi * (0.12 + 0.8 * t)) ** 0.6
        points += [(0.005 + t * 0.019, side * wide, 0.002 + 0.004 * math.sin(t * 2.4) - abs(side) * 0.0008) for side in (-1, 0, 1)]
    for step in range(8):
        a = step * 3
        faces += [(a, a + 3, a + 4, a + 1), (a + 1, a + 4, a + 5, a + 2)]
    petal = mesh_of("petal", points, faces).data
    petal.materials.append(white)
    petal.shade_smooth()
    for i in range(count):
        a = i * 2.39996
        far = 0.012 + 0.0125 * math.sqrt(i) * 1.4
        head = Vector(at) + Vector((math.cos(a) * far, math.sin(a) * far * 0.72, 0.048 + 0.014 * rng.random())) * size
        foot = Vector(at) + Vector((math.cos(a) * far * 0.6, math.sin(a) * far * 0.4, 0.0)) * size
        cord([foot, (foot + head) / 2 + Vector((0.004, 0, 0)), head], 0.0012 * size, green)
        way = (Vector((math.cos(a) * 0.45, math.sin(a) * 0.45 - 0.45, 1))).normalized()
        facing = Matrix.Translation(head) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4() @ Matrix.Diagonal((size, size, size, 1))
        for k in range(17):
            made = bpy.data.objects.new("petal", petal)
            bpy.context.collection.objects.link(made)
            made.matrix_world = facing @ Matrix.Rotation(TAU * k / 17 + rng.uniform(-0.06, 0.06), 4, "Z") @ Matrix.Rotation(rng.uniform(-0.2, 0.1), 4, "Y")
        dome = ball((0, 0, 0), 1, eye, sides=20)
        dome.matrix_world = facing @ Matrix.Translation((0, 0, 0.003)) @ Matrix.Diagonal((0.0068, 0.0068, 0.0037, 1))


def sea_glass(at, size, rng, count=6):
    for i in range(count):
        colour = ("7FD0C4", "A9DCE8", "5FB3A0", "CFE9DA", "4E9FC0", "8FCFB0")[i % 6]
        look = Nodes("sea glass").set(Base_Color=(*linear(colour), 1), Roughness=0.38, IOR=1.4, Transmission_Weight=0.82, Subsurface_Weight=0.0).made
        a = i * 2.39996
        far = 0.0155 * math.sqrt(i)
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=4, radius=0.0185 * size,
            location=Vector(at) + Vector((math.cos(a) * far, math.sin(a) * far * 0.8, 0.011 + (0.016 if i == 0 else 0))) * size)
        made = bpy.context.object
        made.scale = (rng.uniform(0.9, 1.3), rng.uniform(0.75, 1.05), rng.uniform(0.48, 0.62))
        made.rotation_euler = (rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), rng.uniform(0, 3))
        made.data.materials.append(look)
        made.data.shade_smooth()
        lumps = bpy.data.textures.new("lumps", "CLOUDS")
        lumps.noise_scale = 0.03
        rough = made.modifiers.new("lumps", "DISPLACE")
        rough.texture, rough.strength = lumps, 0.010 * size


def mix(kind, at, size, rng):
    x, y, z = at
    if kind == "kelp":
        kelp(at, size, rng)
    elif kind == "shell":
        shell((x - 0.018 * size, y - 0.020 * size, z + 0.004), size, 0.35, 0.25)
        shell((x + 0.022 * size, y - 0.028 * size, z + 0.012), size * 0.8, -0.5, 0.45)
    elif kind == "egg":
        egg((x - 0.024 * size, y + 0.004, z + 0.02 * size), size, (1.35, 0, 0.5))
        egg((x + 0.026 * size, y - 0.012, z + 0.022 * size), size, (1.4, 0, -0.9))
        egg((x + 0.012 * size, y + 0.034 * size, z + 0.022 * size), size, (1.3, 0, 2.2))
    elif kind == "flowers":
        daisies(at, size, rng)
    else:
        sea_glass(at, size, rng)


def brush(at, turn, looks):
    x, y, z = at
    handle = turned(curve_profile([(0, 0.0045), (0.02, 0.006), (0.07, 0.0052), (0.13, 0.0036), (0.155, 0.0044), (0.165, 0.0006)], 6), looks.walnut_up, at, 32)
    ring = turned(curve_profile([(-0.026, 0.0066), (-0.022, 0.0062), (-0.004, 0.0056), (0.002, 0.005)], 4), looks.brass, at, 32)
    hair = turned(curve_profile([(-0.062, 0.0005), (-0.054, 0.0035), (-0.040, 0.0078), (-0.024, 0.0060)], 6), mottled("bristle", "6B4A2C", "C9A477", 0.9, 90, 0.8), at, 32)
    for each in (handle, ring, hair):
        each.rotation_euler = (0, math.pi / 2, turn)


# ---------------------------------------------------------------------------
# The glasshouse behind, the light and the camera.


def bush(at, wide, high, looks, rng, count, bloom=None):
    """A bank of leaves, and flowers on it."""
    leaves = [fan_leaf(blades, size) for blades, size in ((7, 0.26), (5, 0.20), (3, 0.17))]
    for mesh in leaves:
        mesh.materials.append(rng.choice(looks))
    for i in range(count):
        a, up = rng.uniform(0, TAU), rng.random() ** 0.8
        far = wide * math.sqrt(rng.random()) * math.sqrt(max(0.05, 1 - up * up * 0.9))
        out = Vector((math.cos(a), math.sin(a) * 0.7, rng.uniform(0.1, 0.9)))
        spot = Vector(at) + Vector((math.cos(a) * far, math.sin(a) * far * 0.6, up * high))
        if bloom and i % 24 == 0:
            for _ in range(6):
                ball(spot + Vector([rng.uniform(-0.035, 0.035) for _ in range(3)]) + out * 0.08, rng.uniform(0.014, 0.024), bloom, sides=16)
            continue
        made = bpy.data.objects.new("leaf", rng.choice(leaves))
        bpy.context.collection.objects.link(made)
        made.matrix_world = Matrix.Translation(spot) @ out.to_track_quat("X", "Z").to_matrix().to_4x4() @ Matrix.Rotation(rng.uniform(-0.6, 0.6), 4, "X")


def glasshouse(looks, rng):
    frame = plain("frame", "DDE3D6", 0.45)
    sky = Nodes("sky")
    where, height = sky.add("ShaderNodeTexCoord"), sky.add("ShaderNodeSeparateXYZ")
    sky.link(where, "Generated", height, 0)
    shade = sky.ramp([(0.0, "86AE74"), (0.38, "A9C99A"), (0.52, "E4EFE2"), (1.0, "BFDDEA")])
    sky.link(height, "Z", shade, 0)
    sky.link(shade, 0, sky.shader, "Emission Color")
    sky.set(Base_Color=(0, 0, 0, 1), Emission_Strength=0.95)
    board((0, 7.5, 0.6), (18, 0.02, 6), sky.made, 0.001)
    # Glazing bars, a sill, and the low brick wall they stand on.
    for i in range(17):
        board((-4 + i * 0.5, 3.6, 1.3), (0.035, 0.05, 3.6), frame, 0.004)
    for z in (0.62, 1.5):
        board((0, 3.6, z), (10, 0.05, 0.035), frame, 0.004)
    board((0, 3.6, -0.36), (10, 0.12, 0.08), frame, 0.006)
    brick, joint = mottled("brick", "8E4A34", "B86F4F", 0.85, 5, 0.3), plain("mortar", "B9AA94", 0.9)
    board((0, 3.66, -0.68), (10, 0.1, 0.6), joint, 0.002)
    for row in range(7):
        for i in range(44):
            board((-4.8 + i * 0.222 + (row % 2) * 0.111, 3.6, -0.94 + row * 0.078), (0.21, 0.06, 0.066), brick, 0.006)
    # Staging down the back, thick with plants.
    board((0, 2.75, -0.78), (9, 0.75, 0.05), looks.oak, 0.008)
    greens = [leaf_paint(f"bank {i}", c) for i, c in enumerate(("3F7A38", "5F9440", "83AE55", "2F6440", "6E9C62"))]
    blooms = [plain(f"bloom {i}", c, 0.6, Subsurface_Weight=0.2, Subsurface_Scale=0.01) for i, c in enumerate(("E88FA0", "F2C75C", "B79BE0", "F6EEDC", "EC8450"))]
    for i in range(11):
        x = -3.0 + i * 0.6
        side = [(h * 2.0, r * 1.7) for h, r in ((0, 0.0005), (0, 0.09), (0.13, 0.126), (0.131, 0.142), (0.182, 0.149), (0.182, 0.13), (0.15, 0.129), (0.15, 0.0005))]
        turned(side, looks.clay, (x, 2.7, -0.755), 48)
        bush((x, 2.7, -0.48), 0.36, rng.uniform(0.55, 1.15), greens, rng, 230, blooms[i % 5])
    # Ferns hung from the roof, at the sides where they frame the table.
    for x, y, z in ((-1.55, 1.7, 0.78), (1.6, 1.8, 0.86), (-2.6, 2.3, 1.05), (2.7, 2.3, 1.0)):
        bush((x, y, z), 0.27, 0.26, greens, rng, 150)
    # The floor, in stone flags.
    board((0, 1.4, -1.0), (12, 7, 0.04), joint, 0.001)
    stone = mottled("flag", "8C8472", "B5AB95", 0.8, 3, 0.2)
    for i in range(16):
        for j in range(9):
            board((-4.6 + i * 0.6 + (j % 2) * 0.3, -1.0 + j * 0.6, -0.985), (0.585, 0.585, 0.05), stone, 0.012)


def lamp(at, toward, size, power, colour):
    data = bpy.data.lights.new("lamp", "AREA")
    data.size, data.energy, data.color = size, power, colour
    made = bpy.data.objects.new("lamp", data)
    bpy.context.collection.objects.link(made)
    made.matrix_world = Matrix.Translation(at) @ (Vector(at) - Vector(toward)).to_track_quat("Z", "Y").to_matrix().to_4x4()


def shoot(size, across, sight, samples=128, clear=False, stop=0.9):
    scene = bpy.context.scene
    lamp((-1.9, -0.9, 2.3), (0, 0, 0.1), 0.7, 62, (1.0, 0.86, 0.68))
    lamp((1.9, -1.5, 1.6), (0, 0, 0.2), 1.6, 16, (0.80, 0.90, 1.0))
    lamp((0.3, 1.5, 1.9), (0, 0, 0.2), 1.2, 30, (0.95, 1.0, 0.92))
    world = bpy.data.worlds.new("world")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.62, 0.76, 0.80, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.42
    scene.world = world
    data = bpy.data.cameras.new("camera")
    data.sensor_fit = "HORIZONTAL"
    data.angle = 2 * math.atan(across / 2 / AWAY)
    camera = bpy.data.objects.new("camera", data)
    bpy.context.collection.objects.link(camera)
    way = Vector((0, -math.cos(PITCH), math.sin(PITCH)))
    camera.matrix_world = Matrix.Translation(Vector((0, 0, sight)) + way * AWAY) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4()
    data.dof.use_dof = not clear
    data.dof.focus_distance, data.dof.aperture_fstop = AWAY, stop
    scene.camera = camera
    settings = bpy.context.preferences.addons["cycles"].preferences
    scene.render.engine = "CYCLES"
    for kind in ("OPTIX", "CUDA"):
        try:
            settings.compute_device_type = kind
        except TypeError:
            continue
        settings.get_devices()
        if any(device.type == kind for device in settings.devices):
            for device in settings.devices:
                device.use = device.type == kind
            scene.cycles.device = "GPU"
            break
    scene.cycles.samples, scene.cycles.use_denoising = samples, True
    scene.cycles.max_bounces, scene.cycles.transmission_bounces = 12, 12
    scene.render.film_transparent = clear
    scene.cycles.film_transparent_glass = clear
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.view_settings.exposure = 0.35
    scene.render.resolution_x, scene.render.resolution_y = size
    bpy.context.view_layer.update()
    return scene


def seen(scene, point):
    """Where a point is in the picture, in shares of its width and height from the top left."""
    at = world_to_camera_view(scene, scene.camera, Vector(point))
    return at.x, 1 - at.y, at.z


def frame(scene, low, high):
    """The part of the picture that holds a block, and a little round it."""
    corners = [seen(scene, (x, y, z)) for x in (low[0], high[0]) for y in (low[1], high[1]) for z in (low[2], high[2])]
    return [round(v, 5) for v in (min(c[0] for c in corners), min(c[1] for c in corners), max(c[0] for c in corners), max(c[1] for c in corners))]


def draw(scene, name, part=None, clear=False, quality=84):
    render = scene.render
    render.image_settings.file_format = "WEBP"
    render.image_settings.color_mode = "RGBA" if clear else "RGB"
    render.image_settings.quality = quality
    render.use_border = render.use_crop_to_border = part is not None
    if part:
        # On whole pixels, so that a part lies exactly over the picture it is part of.
        wide, high = render.resolution_x, render.resolution_y
        left, top = math.floor(part[0] * wide), math.floor(part[1] * high)
        right, bottom = math.ceil(part[2] * wide), math.ceil(part[3] * high)
        render.border_min_x, render.border_max_x = (left + 0.01) / wide, (right + 0.01) / wide
        render.border_min_y, render.border_max_y = 1 - (bottom - 0.01) / high, 1 - (top - 0.01) / high
        part = [round(v, 6) for v in (left / wide, top / high, right / wide, bottom / high)]
    render.filepath = str(OUT / "breeding" / f"{name}.webp")
    bpy.ops.render.render(write_still=True)
    return part


def fresh():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    BALLS.clear()
    return random.Random(8), Looks()


def making(build):
    before = set(bpy.data.objects)
    build()
    return set(bpy.data.objects) - before


def clear_away(made):
    for each in made:
        bpy.data.objects.remove(each)


def paper(spots, looks):
    board((spots.brush[0] + 0.03, spots.brush[1], 0.0015), (0.19, 0.135, 0.0022), looks.paper, 0.0008, 0.1)


def table(kind):
    rng, looks = fresh()
    spots = Set(kind == "tall")
    workbench(looks, rng, spots)
    for x, y in spots.pots:
        pot((x, y, 0), 1.0, looks, rng)
    if not spots.tall:
        paper(spots, looks)
    glasshouse(looks, rng)
    scene = shoot(spots.size, spots.across, spots.sight, stop=2.6 if spots.tall else 0.9)
    draw(scene, kind, quality=86)
    boxes = [frame(scene, (x - 0.092, y - 0.072, 0), (x + 0.092, y + 0.072, 0.10)) for x, y in spots.boxes]
    dishes = [frame(scene, (x - 0.092, y - 0.092, spots.step), (x + 0.092, y + 0.092, spots.step + 0.085)) for x, y in spots.dishes]

    def hull(parts):
        return [min(p[0] for p in parts), min(p[1] for p in parts), max(p[2] for p in parts), max(p[3] for p in parts)]

    made = making(lambda: [mix(each, (x, y, 0.022), 1.12, rng) for each, (x, y) in zip(KINDS, spots.boxes)])
    full = draw(scene, f"{kind}-boxes", hull(boxes))
    clear_away(made)
    for each in KINDS:
        made = making(lambda: [mix(each, (x, y, spots.step + 0.010), 0.85, rng) for x, y in spots.dishes])
        held = draw(scene, f"{kind}-{each}", hull(dishes))
        clear_away(made)

    def spot(x, y, z):
        """Where it is, and how wide a metre is there."""
        at = seen(scene, (x, y, z))
        beside = seen(scene, (x + 0.1, y, z))
        return [round(at[0], 5), round(at[1], 5), round((beside[0] - at[0]) * 10, 5)]

    (OUT / "breeding" / f"{kind}.json").write_text(json.dumps({
        "size": spots.size,
        "safe": frame(scene, (-0.53 if spots.tall else -0.90, spots.front, 0), (0.53 if spots.tall else 0.90, 0.33, SHELF + (0.3 if spots.tall else 0.13))),
        "pots": [spot(x, y, 0.17) for x, y in spots.pots],
        "potAt": [frame(scene, (x - 0.155, y - 0.15, 0), (x + 0.155, y + 0.15, 0.50)) for x, y in spots.pots],
        "stand": spot(*STAND, 0.056),
        "standAt": frame(scene, (STAND[0] - 0.2, STAND[1] - 0.2, 0), (STAND[0] + 0.2, STAND[1] + 0.2, 0.52)),
        "shelf": [spot(x, y, z + 0.043) for x, y, z in spots.shelf],
        "brush": spot(*spots.brush, 0.012),
        "boxes": boxes, "full": full, "dishes": dishes, "held": held,
    }) + "\n", encoding="utf-8", newline="\n")


def pieces():
    """Each is drawn alone at the middle of the table, with where it stands in its picture."""
    ids = json.loads((OUT / "packs/base/strains.json").read_text(encoding="utf-8"))
    ids = [each["id"].split(":")[-1] for each in (ids["strains"] if isinstance(ids, dict) else ids)]
    places = {}

    def alone(name, build, foot, low, high):
        rng, looks = fresh()
        build(looks, rng)
        scene = shoot((2000, 1500), 2.6, 0.12, 160, clear=True)
        part = draw(scene, name, frame(scene, low, high), clear=True, quality=88)
        at = seen(scene, foot)
        metre = (seen(scene, (foot[0] + 0.1, *foot[1:]))[0] - at[0]) * 10
        wide, high = part[2] - part[0], part[3] - part[1]
        # Its width in metres, its shape, and where its foot is in it.
        places[name] = [round(wide / metre, 5), round(wide * 2000 / (high * 1500), 5), round((at[0] - part[0]) / wide, 5), round((at[1] - part[1]) / high, 5)]

    for name in ids:
        alone(name, lambda looks, rng: plant(name, (0, 0.03, 0.17), 0.98), (0, 0.03, 0.17), (-0.24, -0.1, 0.14), (0.24, 0.1, 0.66))
    alone("sprout", lambda looks, rng: sprout((*STAND, 0.05)), (*STAND, 0.056), (-0.06, 0, 0.045), (0.06, 0.1, 0.15))
    alone("bell", lambda looks, rng: bell(looks), (*STAND, 0.056), (-0.19, -0.13, 0.045), (0.19, 0.23, 0.56))
    alone("cloth", lambda looks, rng: linen(looks), (*STAND, 0.056), (-0.36, -0.32, 0.0), (0.36, 0.42, 0.60))
    alone("brush", lambda looks, rng: brush((0, -0.28, 0.012), 0.25, looks), (0, -0.28, 0.012), (-0.08, -0.32, 0), (0.18, -0.22, 0.03))
    (OUT / "breeding/pieces.json").write_text(json.dumps(places) + "\n", encoding="utf-8", newline="\n")


def sprout(at):
    green, stalk = leaf_paint("sprout", "7FB04A"), plain("sprout stem", "9DBB6A", 0.6)
    foot = Vector(at)
    top = foot + Vector((0.003, 0, 0.055))
    cord([foot, foot + Vector((-0.003, 0, 0.03)), top], 0.0025, stalk)
    for i, (turn, long, up) in enumerate(((0.2, 0.038, 0.5), (math.pi + 0.2, 0.038, 0.5), (1.6, 0.030, 0.9), (4.6, 0.032, 0.8))):
        leaf = place(mesh_of("leaf", *leaflet(long, 0.012 if i < 2 else 0.009, 7)), green)
        way = Vector((math.cos(turn), math.sin(turn), up)).normalized()
        leaf.matrix_world = Matrix.Translation(top) @ way.to_track_quat("X", "Z").to_matrix().to_4x4()


def room():
    """The table as it stands in the greenhouse: the same one, with its colours painted on."""
    rng, looks = fresh()
    spots = Set(False)
    workbench(looks, rng, spots)
    for x, y in spots.pots:
        pot((x, y, 0), 1.0, looks, rng)
    glass = making(lambda: bell(looks))
    bpy.context.view_layer.update()
    dome = next(each for each in glass if each.data.materials[0] == looks.glass)
    whole = [each for each in bpy.data.objects if each.type == "MESH" and each != dome]
    for each in (*whole, dome):
        solid = bpy.data.meshes.new_from_object(each.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        each.modifiers.clear()
        each.data = solid
    bpy.ops.object.select_all(action="DESELECT")
    for each in whole:
        each.select_set(True)
    bpy.context.view_layer.objects.active = whole[0]
    bpy.ops.object.join()
    made = bpy.context.object
    made.name = "breeding-table"
    fewer = made.modifiers.new("fewer", "DECIMATE")
    fewer.ratio = 0.36
    bpy.ops.object.modifier_apply(modifier="fewer")
    bpy.ops.object.transform_apply()
    for layer in list(made.data.uv_layers):
        made.data.uv_layers.remove(layer)
    made.data.uv_layers.new(name="paint")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.0015)
    bpy.ops.object.mode_set(mode="OBJECT")
    scene = shoot((64, 64), 2.6, 0.12, 48)
    scene.render.bake.margin = 4
    paints = []
    for kind in ("DIFFUSE", "AO"):
        image = bpy.data.images.new(kind, 1024, 1024)
        for slot in made.material_slots:
            tree = slot.material.node_tree
            shader = next(node for node in tree.nodes if node.type == "BSDF_PRINCIPLED")
            shader.inputs["Metallic"].default_value = 0
            node = tree.nodes.new("ShaderNodeTexImage")
            node.image = image
            tree.nodes.active = node
        bpy.ops.object.bake(type=kind, pass_filter={"COLOR"} if kind == "DIFFUSE" else set())
        paints.append(list(image.pixels))
    colour, shade = paints
    done = bpy.data.images.new("breeding-table", 1024, 1024)
    done.pixels = [1 if i % 4 == 3 else c * (0.35 + 0.65 * s) for i, (c, s) in enumerate(zip(colour, shade))]
    done.pack()
    painted = Nodes("painted").set(Roughness=0.6)
    node = painted.add("ShaderNodeTexImage")
    node.image = done
    painted.link(node, "Color", painted.shader, "Base Color")
    made.data.materials.clear()
    made.data.materials.append(painted.made)
    clear = Nodes("clear").set(Base_Color=(0.85, 0.95, 0.94, 1), Roughness=0.1, Alpha=0.22).made
    clear.surface_render_method = "BLENDED"
    dome.data.materials.clear()
    dome.data.materials.append(clear)
    bpy.ops.object.select_all(action="DESELECT")
    for each in (made, dome):
        each.location.z += 0.86
        each.select_set(True)
    print("triangles", sum(len(p.vertices) - 2 for each in (made, dome) for p in each.data.polygons))
    bpy.ops.export_scene.gltf(filepath=str(OUT / "home/breeding-table.glb"), use_selection=True, export_apply=True,
                              export_image_format="JPEG", export_image_quality=85)


def look(file):
    rng, looks = fresh()
    spots = Set(False)
    workbench(looks, rng, spots)
    for (x, y), strain in zip(spots.pots, ("pale_laurel", "purple_haze")):
        plant(strain, (x, y, pot((x, y, 0), 1.0, looks, rng)), 0.98)
    plant("royal_violet", (*STAND, 0.052), 0.70)
    bell(looks)
    for (x, y), kind in zip(spots.boxes, KINDS):
        mix(kind, (x, y, 0.022), 1.12, rng)
    mix("shell", (*spots.dishes[0], 0.010), 0.85, rng)
    mix("glass", (*spots.dishes[1], 0.010), 0.85, rng)
    paper(spots, looks)
    brush((*spots.brush, 0.012), 0.25, looks)
    glasshouse(looks, rng)
    scene = shoot((1600, 900), 2.28, 0.19)
    scene.render.filepath = str(Path(file).resolve())
    bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    what = ARGS[0] if ARGS else "look"
    if what == "look":
        look(ARGS[1])
    elif what in ("wide", "tall"):
        table(what)
    else:
        {"pieces": pieces, "room": room}[what]()
