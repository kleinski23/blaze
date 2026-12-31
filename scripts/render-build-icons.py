"""The pictures in the build bar, one for each piece.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-build-icons.py

Decorations are read from the catalogue in `src/farm/yard.rs`. The structures the game
builds from blocks are drawn here to match `model` in `src/farm/build.rs`.
"""
import math
import json
import re
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Vector

root = Path(__file__).parent.parent
assets = root / "assets/farm"
out = assets / "ui/build"

WOOD, IRON, BRASS = (0.55, 0.32, 0.16), (0.14, 0.21, 0.22), (0.84, 0.56, 0.23)
BLUE, WARM, COOL = (0.12, 0.24, 0.39), (1.0, 0.66, 0.31), (0.84, 0.92, 1.0)


def paint(rgb, glow=0.0):
    mat = bpy.data.materials.new("paint")
    mat.use_nodes = True
    shader = mat.node_tree.nodes["Principled BSDF"]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    shader.inputs["Base Color"].default_value = (*linear, 1)
    shader.inputs["Roughness"].default_value = 0.8
    shader.inputs["Emission Color"].default_value = (*linear, 1)
    shader.inputs["Emission Strength"].default_value = glow
    return mat


def block(at, size, rgb, turn=0.0, glow=0.0, round_=False):
    """A block at the game's x, height and z, turned about the upright."""
    x, y, z = at
    if round_:
        bpy.ops.mesh.primitive_cylinder_add(vertices=16, radius=0.5, depth=1)
    else:
        bpy.ops.mesh.primitive_cube_add(size=1)
    part = bpy.context.object
    part.scale = (size[0], size[2], size[1])
    part.location = (x, -z, y)
    part.rotation_euler.z = turn
    part.data.materials.append(paint(rgb, glow))
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    bevel = part.modifiers.new("bevel", "BEVEL")
    bevel.width = 0.012


def model(path):
    return lambda: bpy.ops.import_scene.gltf(filepath=str(assets / f"{path}.glb"))


def cedar_fence():
    """A post with a half run each way, to show one run through."""
    model("fixtures/cedar-post")()
    for turn in (0, math.pi):
        for name, reach in (("cedar-rail", 0.0), ("cedar-post", 0.92)):
            before = set(bpy.context.scene.objects)
            model(f"fixtures/{name}")()
            for obj in set(bpy.context.scene.objects) - before:
                if obj.parent is None:
                    obj.rotation_mode = "XYZ"
                    obj.rotation_euler.z = turn
                    obj.location.x = math.cos(turn) * reach
                    if name == "cedar-rail":
                        obj.scale.x = 0.92


def joined(path):
    """A fence or hedge is half a run each way; show one run through."""

    def build():
        for turn in (0, math.pi):
            before = set(bpy.context.scene.objects)
            model(path)()
            for obj in set(bpy.context.scene.objects) - before:
                if obj.parent is None:
                    obj.rotation_mode = "XYZ"
                    obj.rotation_euler.z += turn
                    if turn:
                        # A hair larger, or the two posts' shared faces render black.
                        obj.scale *= 1.004

    return build


def fruiting(path, rgb):
    """A fruit tree: the tree with its fruit hung about the side the camera sees."""

    def build():
        model(path)()
        for x, y, z in ((-0.42, 1.55, 0.72), (0.1, 1.35, 0.8), (0.46, 1.75, 0.7), (-0.1, 2.0, 0.8), (0.3, 1.4, 0.82)):
            block((x, y, z), (0.17, 0.17, 0.17), rgb, round_=True)

    return build


def render(key, build, size=144, destination=None):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    build()
    scene = bpy.context.scene
    bpy.context.view_layer.update()
    corners = [
        obj.matrix_world @ Vector(corner)
        for obj in scene.objects
        if obj.type == "MESH"
        for corner in obj.bound_box
    ]
    middle = Vector(
        (max(c[i] for c in corners) + min(c[i] for c in corners)) / 2 for i in range(3)
    )
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    away = Vector((3.4, -7, 4.2)).normalized()
    camera.rotation_euler = (-away).to_track_quat("-Z", "Y").to_euler()
    turn = camera.rotation_euler.to_matrix()
    seen = [turn.transposed() @ (c - middle) for c in corners]
    low = Vector((min(v.x for v in seen), min(v.y for v in seen), 0))
    high = Vector((max(v.x for v in seen), max(v.y for v in seen), 0))
    camera.location = middle + turn @ ((low + high) / 2) + away * 20
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = max(high.x - low.x, high.y - low.y) * 1.04
    for direction, energy in (((-3, -4, 6), 3.2), ((4, -1, 3), 1.2)):
        sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
        scene.collection.objects.link(sun)
        sun.data.energy = energy
        sun.rotation_euler = (-Vector(direction)).to_track_quat("-Z", "Y").to_euler()
    scene.world = bpy.data.worlds.new("sky")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes["Background"]
    sky.inputs["Color"].default_value = (0.8, 0.85, 1, 1)
    sky.inputs["Strength"].default_value = 0.55
    scene.view_settings.view_transform = "Standard"
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 24
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = size
    scene.render.image_settings.file_format = "WEBP"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.quality = 90
    scene.render.filepath = str(destination or out / f"{key}.webp")
    bpy.ops.render.render(write_still=True)


catalogue = (root / "src/farm/yard.rs").read_text(encoding="utf-8")
decorations = re.findall(r'^\s+(?:e|lit|gate|arch|tier)\("([\w-]+)", "([\w/-]+)",', catalogue, re.M)
pieces = {key: model(path) for key, path in decorations}
pieces |= {
    **{
        key: joined(f"yard/{key}")
        for key in ("picket-fence", "hedge-1x1", "iron-fence", "ranch-fence", "stone-wall",
                    "brick-wall", "bamboo-fence", "rope-fence", "holiday-fence")
    },
    "cedar-fence": cedar_fence,
    "solar-lantern": model("fixtures/solar-lantern"),
    "solar-battery": model("fixtures/solar-battery"),
    "led-light": model("fixtures/led-light"),
    "greenhouse": model("world/greenhouse"),
    "potting-shed": model("world/terrace-1"),
    "water-pipe": model("fixtures/water-pipe"),
}
def street_lamp():
    stone, bark = (0.47, 0.45, 0.43), (0.34, 0.21, 0.13)
    block((0, 0.11, 0), (0.36, 0.22, 0.36), stone)
    block((0, 1.2, 0), (0.12, 2.1, 0.12), bark, round_=True)
    block((0.2, 2.18, 0), (0.46, 0.06, 0.06), IRON)
    block((0.4, 1.79, 0), (0.3, 0.3, 0.3), WARM, glow=1.2, round_=True)
    block((0.4, 2.0, 0), (0.44, 0.1, 0.44), IRON, round_=True)


pieces["street-lamp"] = street_lamp


def put(name, x, z, turn=0.0):
    """Stands a piece from `scripts/model-house.py` at the game's x and z."""
    before = set(bpy.context.scene.objects)
    model(f"house/{name}")()
    for obj in set(bpy.context.scene.objects) - before:
        obj.rotation_mode = "XYZ"
        obj.rotation_euler.z = turn
        obj.location = (x, -z, 0)


def door(kind, x, z):
    """A door shut in its frame."""
    put(f"door-{kind}", x, z)
    put(f"leaf-{kind}", x - 0.29, z)
    if (assets / f"house/leaf-{kind}-r.glb").is_file():
        put(f"leaf-{kind}-r", x + 0.29, z)


def house(shape="gable"):
    """A small house put together from its pieces."""
    cell, half = 0.92, 1.38
    for i in range(3):
        at = (i - 1) * cell
        put("plaster-doorbase" if i == 1 else "plaster-wall", at, half)
        if i == 1:
            door("arched", at, half)
        else:
            put("window-cottage", at, half)
        put("plaster-wall", at, -half, math.pi)
        put("plaster-wall", half, at, math.pi / 2)
        put("plaster-wall", -half, at, -math.pi / 2)
    put("window-cottage", half, 0, math.pi / 2)
    for x in (-half, half):
        for z in (-half, half):
            put("plaster-post", x, z)
    sides = ((half, math.pi / 2), (-half, -math.pi / 2))
    if shape == "gable":
        for i in range(3):
            put("red-roof-3", (i - 1) * cell, 0, math.pi / 2)
        for x, turn in sides:
            put("plaster-gable-3", x, 0, turn)
            put("red-end-3", x, 0, turn)
    elif shape == "hip":
        for x, turn in sides:
            put("red-hip-3", x, 0, turn)
    else:
        for i in range(3):
            at = (i - 1) * cell
            for j in range(3):
                put("red-flat", at, (j - 1) * cell)
            for x, z, turn in ((at, half, 0), (at, -half, math.pi), (half, at, math.pi / 2),
                               (-half, at, -math.pi / 2)):
                put("red-parapet", x, z, turn)


def walls(style):
    """A corner of two walls."""

    def build():
        put(f"{style}-wall", 0, 0.46)
        put(f"{style}-wall", 0.46, 0, math.pi / 2)
        put(f"{style}-post", 0.46, 0.46)

    return build


def roof(colour):
    def build():
        put(f"{colour}-roof-3", 0, 0, math.pi / 2)
        for x, turn in ((0.46, math.pi / 2), (-0.46, -math.pi / 2)):
            put(f"{colour}-end-3", x, 0, turn)

    return build


def set_in(fitting):
    """A window in its wall."""

    def build():
        put("plaster-wall", 0, 0)
        put(fitting, 0, 0)

    return build


def hung(kind):
    def build():
        put("plaster-doorbase", 0, 0)
        door(kind, 0, 0)

    return build


def shaped(shape):
    return lambda: house(shape)


def floored(style):
    return lambda: put(f"floor-{style}", 0, 0)


def upgrade():
    """A low timber wall, a tall stone one, and an arrow over the low one."""
    put("timber-stub", -0.5, 0)
    put("stone-wall", 0.5, 0)
    gold = (0.95, 0.72, 0.28)
    block((-0.5, 0.7, 0), (0.16, 0.5, 0.16), gold)
    for step, width in enumerate((0.5, 0.32, 0.14)):
        block((-0.5, 1.0 + step * 0.11, 0), (width, 0.11, 0.16), gold)


def glasshouse(w, d):
    """A glass greenhouse `w` squares across and `d` deep, its door to the front."""

    def build():
        cell = 0.92
        x0, z0 = -(w - 1) * cell / 2, -(d - 1) * cell / 2
        half_x, half_z = w * cell / 2, d * cell / 2
        for i in range(w):
            for j in range(d):
                put("floor-plank", x0 + i * cell, z0 + j * cell)
        for i in range(w):
            x = x0 + i * cell
            put("glass-wall", x, -half_z, math.pi)
            if i == w // 2:
                put("glass-doorbase", x, half_z)
                door("glazed", x, half_z)
            else:
                put("glass-wall", x, half_z)
            put(f"glass-roof-{d}", x, 0, math.pi / 2)
        for j in range(d):
            z = z0 + j * cell
            put("glass-wall", half_x, z, math.pi / 2)
            put("glass-wall", -half_x, z, -math.pi / 2)
        for x, turn in ((half_x, math.pi / 2), (-half_x, -math.pi / 2)):
            put(f"glass-gable-{d}", x, 0, turn)
            put(f"glass-end-{d}", x, 0, turn)

    return build


built = assets / "house"
pieces |= {f"greenhouse-{w}x{d}": glasshouse(w, d) for w, d in ((4, 4), (8, 4), (8, 6), (10, 6))}
pieces["house-upgrade"] = upgrade
pieces["house-stairs"] = lambda: put("stairs-plank", 0, 0, 2.4)
pieces |= {f"house-stairs-{name}": lambda name=name: put(f"stairs-{name}", 0, 0, 2.4)
           for name in ("banister", "runner", "floating")}
pieces |= {f"house-shape-{shape}": shaped(shape) for shape in ("gable", "hip", "flat")}
pieces |= {f"house-floor-{p.stem[6:]}": floored(p.stem[6:]) for p in built.glob("floor-*.glb")}
pieces |= {f"house-walls-{style}": walls(style)
           for style in (p.name.removesuffix("-wall.glb") for p in built.glob("*-wall.glb"))}
pieces |= {f"house-roof-{colour}": roof(colour)
           for colour in (p.name.removesuffix("-roof-3.glb") for p in built.glob("*-roof-3.glb"))}
pieces |= {f"house-window-{p.stem[7:]}": set_in(p.stem) for p in built.glob("window-*.glb")}
pieces |= {f"house-door-{p.stem[5:]}": hung(p.stem[5:]) for p in built.glob("door-*.glb")}


# The ground surfaces and the land tools, made with the kit the decorations use.
base = runpy.run_path(str(Path(__file__).with_name("model-buildings.py")))
Kit = runpy.run_path(str(Path(__file__).with_name("craft.py")))["kit"](base)


def crafted(draw, seed=7):
    def build():
        k = Kit(seed)
        k.dye = lambda name, colour, rough=0.9: base["material"](name, colour, rough)
        k.earth = k.dye("Earth", "7A5638")
        k.turf = [k.dye(f"Turf {i}", c) for i, c in enumerate(("6E9A42", "82AC4E", "5E8A3C"))]
        draw(k)
        k.c.build("picture")

    return build


def inside(x, z, reach=0.44):
    """Within a hexagon with points to the left and right."""
    x, z = abs(x), abs(z)
    return z < reach * 0.866 and x * 0.866 + z * 0.5 < reach * 0.866


def scattered(k, count, reach=0.42):
    for i in range(count * 2):
        x, z = 0.95 * ((i * 0.754877) % 1) - 0.475, 0.95 * ((i * 0.569840) % 1) - 0.475
        if inside(x, z, reach):
            yield i, x, z


def bed(k, top, sides=None):
    """A cut hexagon of ground, its surface at 0.12."""
    k.lathe((0, 0, 0), [(0, 0.45), (0.03, 0.50), (0.10, 0.50)], sides or k.earth, 6)
    k.lathe((0, 0.09, 0), [(0, 0.505), (0.02, 0.505), (0.032, 0.475), (0.033, 0.01)], top, 6)


def blades(k, x, z, tall, mats, count=5, wide=0.011, y=0.115):
    for n in range(count):
        a = n * 2.4 + x * 40
        far = tall * k.rng.uniform(0.25, 0.6)
        k.broad((x, y, z), (x + math.cos(a) * far, y + tall * k.rng.uniform(0.7, 1.1), z + math.sin(a) * far), wide, mats, 0.02)


def verge(k, count=22):
    """Grass at the rim of a laid surface."""
    for i in range(count):
        a = i * math.tau / count
        reach = 0.43 / max(abs(math.cos(a - math.pi / 6 - n * math.pi / 3)) for n in range(6))
        blades(k, math.cos(a) * reach, math.sin(a) * reach, 0.07, k.turf, 4)


def dirt(k):
    bed(k, k.earth)
    for i, x, z in scattered(k, 26):
        k.blob((x, 0.123, z), (0.03 + 0.025 * (i % 3), 0.012, 0.03 + 0.02 * (i % 2)), k.dye(f"Dirt {i % 2}", ("8F6845", "6A4A30")[i % 2]), 1)
    for i, x, z in scattered(k, 9):
        k.blob((-x, 0.13, z), (0.022, 0.016, 0.02), k.stone, 1)
    verge(k)


def stone(k):
    bed(k, k.earth)
    for x, z, r in [(0, 0, 0.155)] + [(0.3 * math.cos(i * math.pi / 3), 0.3 * math.sin(i * math.pi / 3), 0.14) for i in range(6)]:
        k.blob((x, 0.125, z), (r, 0.045, r * 0.96), k.stone, 3, 0.10)
    verge(k)


def gravel(k):
    bed(k, k.stone[1])
    for i, x, z in scattered(k, 130, 0.455):
        r = 0.024 + 0.014 * k.rng.random()
        k.blob((x, 0.128, z), (r, r * 0.7, r * 0.9), k.stone if i % 4 else k.linen[1], 1)


def grass(k):
    bed(k, k.turf[0])
    for i, x, z in scattered(k, 120, 0.46):
        blades(k, x, z, 0.12, k.turf, 5)


def meadow(k):
    bed(k, k.turf[0])
    for i, x, z in scattered(k, 100, 0.46):
        blades(k, x, z, 0.11, k.turf, 4)
    for i, x, z in scattered(k, 17, 0.42):
        top = 0.25 + 0.07 * k.rng.random()
        k.rod((x, 0.12, z), (x, top, z), 0.005, k.turf[2])
        k.flower((x, top, z), 0.055, (k.bloom[0], k.bloom[3], k.linen[2], k.bloom[2])[i % 4])


def clover(k):
    greens = [k.dye(f"Clover {i}", c) for i, c in enumerate(("4F8A4A", "62A05A", "437A45"))]
    bed(k, greens[2])
    for i, x, z in scattered(k, 85, 0.45):
        y = 0.165 + 0.035 * k.rng.random()
        turn = i * 1.3
        k.rod((x, 0.12, z), (x, y, z), 0.004, greens[2])
        for n in range(3):
            a = turn + n * math.tau / 3
            k.blob((x + math.cos(a) * 0.024, y, z + math.sin(a) * 0.024), (0.026, 0.007, 0.026), greens[i % 3], 1, 0)
    for i, x, z in scattered(k, 9, 0.36):
        k.rod((x, 0.12, z), (x, 0.24, z), 0.004, greens[0])
        k.blob((x, 0.25, z), (0.022, 0.02, 0.022), k.linen[2], 2, 0.2)


def long_grass(k):
    straw = [k.dye(f"Long grass {i}", c) for i, c in enumerate(("A3A24A", "8C9A42", "BDB35E"))]
    bed(k, k.turf[2])
    for i, x, z in scattered(k, 75, 0.45):
        blades(k, x, z, 0.32, straw, 6, 0.010)


def sand(k):
    pale = k.dye("Sand", "E5C98F")
    bed(k, pale, k.dye("Wet sand", "C9A468"))
    for j in range(7):
        z = -0.33 + j * 0.11
        pts = [(x, 0.121, z + 0.018 * math.sin(x * 14 + j)) for x in (-0.45 + i * 0.045 for i in range(21)) if inside(x, z, 0.45)]
        if len(pts) > 2:
            k.path(pts, [0.004] + [0.013] * (len(pts) - 2) + [0.004], pale, 7)
    for x, z, mat in ((0.16, 0.13, k.bloom[0]), (-0.2, 0.2, k.linen[2])):
        for n in range(-3, 4):
            k.path([(x, 0.13, z + 0.03), (x + n * 0.013, 0.15, z), (x + n * 0.018, 0.13, z - 0.045 + abs(n) * 0.006)], [0.004, 0.010, 0.006], mat, 7)


def cobble(k):
    bed(k, k.dye("Mortar", "5B4B3A"))
    grey = [k.dye(f"Cobble {i}", c) for i, c in enumerate(("8B867A", "76726A", "9A9282", "6A6A68"))]
    for r in range(-4, 5):
        for c in range(-4, 5):
            x, z = (c + (r % 2) * 0.5) * 0.125, r * 0.108
            if inside(x, z, 0.45):
                k.blob((x, 0.12, z), (0.058, 0.042, 0.05), grey, 2, 0.12)


def square(k, joint, edge=None):
    """A square of paving's bed, for surfaces with a border of their own."""
    k.block((0, 0.055, 0), (1.0, 0.11, 1.0), k.earth, 0.02)
    k.block((0, 0.105, 0), (0.97, 0.03, 0.97), joint, 0.008)
    if edge:
        for side in (-1, 1):
            edge(side * 0.40)


def bricks(k, x, z, w, d, mats, yaw=0.0, high=0.03):
    k.block((x, 0.122, z), (w, high, d), mats, 0.008, yaw=yaw)


def brick(k):
    square(k, k.linen[0])
    for r in range(8):
        for c in range(-3, 4):
            x = c * 0.235 + (r % 2) * 0.1175
            lo, hi = max(-0.47, x - 0.11), min(0.47, x + 0.11)
            if hi - lo > 0.05:
                bricks(k, (lo + hi) / 2, -0.413 + r * 0.118, hi - lo, 0.105, k.red)


def planks(k):
    square(k, k.timber[1])
    for r in range(6):
        z = -0.4 + r * 0.16
        joint = 0.18 * (-1) ** r
        for lo, hi in ((-0.485, joint - 0.005), (joint + 0.005, 0.485)):
            k.block(((lo + hi) / 2, 0.13, z), (hi - lo, 0.04, 0.148), k.plank, 0.01)
            for x in (lo + 0.03, hi - 0.03):
                for dz in (-0.04, 0.04):
                    k.blob((x, 0.151, z + dz), (0.009, 0.004, 0.009), k.iron, 1, 0)


def border(k, mat, motif):
    def edge(x):
        k.block((x, 0.122, 0), (0.17, 0.035, 0.97), mat, 0.008)
        for i in range(6):
            motif(x, -0.4 + i * 0.16)

    return edge


def diamond_tiles(k, rows):
    for r in range(-6, 7):
        for c in range(-3, 4):
            x, z = c * 0.20 + (r % 2) * 0.10, r * 0.10
            if abs(x) < 0.27 and abs(z) < 0.43:
                k.block((x, 0.122, z), (0.132, 0.03, 0.132), rows[r % len(rows)], 0.006, yaw=math.pi / 4)


def terracotta(k):
    black = k.dye("Black tile", "33302F", 0.5)
    square(k, k.dye("Dark joint", "4A2E26"), border(k, black, lambda x, z: k.block((x, 0.14, z), (0.075, 0.012, 0.075), k.linen[2], 0.004, yaw=math.pi / 4)))
    diamond_tiles(k, [k.red])


def victorian(k):
    slate = k.dye("Blue tile", "46536A", 0.5)
    square(k, k.linen[0], border(k, slate, lambda x, z: k.block((x, 0.14, z), (0.03, 0.012, 0.13), k.linen[2], 0.004)))
    diamond_tiles(k, [k.red, slate])


def edged_brick(k):
    square(k, k.linen[0], lambda x: [k.block((x, 0.125, -0.4 + i * 0.16), (0.155, 0.045, 0.148), k.stone, 0.018) for i in range(6)])
    for x in range(-2, 3):
        for r in range(7):
            z = -0.42 + r * 0.155 - (x % 2) * 0.077
            lo, hi = max(-0.48, z - 0.072), min(0.48, z + 0.072)
            if hi - lo > 0.04:
                bricks(k, x * 0.122, (lo + hi) / 2, 0.112, hi - lo, k.red)


def herring(k):
    square(k, k.linen[0], lambda x: [bricks(k, x, -0.42 + i * 0.12, 0.16, 0.11, k.timber[2]) for i in range(8)])
    w = 0.098
    for c in range(-7, 8):
        for r in range(-7, 8):
            long = {0: (2, 1), 3: (1, 2)}.get((c - r) % 4)
            if long:
                lo = [max(-0.31, c * w), max(-0.48, r * w)]
                hi = [min(0.31, (c + long[0]) * w), min(0.48, (r + long[1]) * w)]
                if hi[0] - lo[0] > 0.04 and hi[1] - lo[1] > 0.04:
                    bricks(k, (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, hi[0] - lo[0] - 0.01, hi[1] - lo[1] - 0.01, k.red)


def marbled(k):
    white, grey = k.dye("White marble", "EEE9DF", 0.3), k.dye("Grey marble", "A4A8A8", 0.3)
    green = k.dye("Green marble", "2F5B4C", 0.3)
    square(k, k.linen[1], border(k, green, lambda x, z: k.block((x, 0.14, z), (0.022, 0.012, 0.15), k.brass, 0.003)))
    for c in range(3):
        for r in range(5):
            x, z = (c - 1) * 0.205, (r - 2) * 0.194
            k.block((x, 0.122, z), (0.198, 0.03, 0.187), grey if (c + r) % 2 else white, 0.006)
            vein = white if (c + r) % 2 else grey
            k.path([(x - 0.08, 0.137, z - 0.03 + 0.02 * r % 0.05), (x, 0.137, z + 0.02), (x + 0.07, 0.137, z + 0.07 - 0.03 * c)], [0.001, 0.003, 0.001], vein, 5)


def log_rounds(k):
    bed(k, k.earth)
    for r in range(-3, 4):
        for c in range(-3, 4):
            x, z = (c + (r % 2) * 0.5) * 0.19, r * 0.165
            if not inside(x, z, 0.44):
                continue
            size = 0.082 + 0.012 * k.rng.random()
            k.lathe((x, 0.10, z), [(0, size), (0.045, size)], k.timber[1])
            k.lathe((x, 0.143, z), [(0, size * 0.9), (0.008, size * 0.86), (0.009, 0.004)], k.plank)
            for ring in (0.62, 0.36):
                k.path([(x + math.cos(a) * size * ring, 0.152, z + math.sin(a) * size * ring) for a in (i * math.tau / 16 for i in range(17))], [0.003] * 17, k.timber[2], 5)
    verge(k)


def stepping(k):
    bed(k, k.turf[0])
    slabs = ((-0.2, -0.24, 0.16), (0.17, -0.08, 0.17), (-0.16, 0.14, 0.16), (0.2, 0.28, 0.13))
    for x, z, r in slabs:
        k.blob((x, 0.13, z), (r, 0.045, r * 0.85), k.stone, 3, 0.10)
    for i, x, z in scattered(k, 105, 0.46):
        if all((x - a) ** 2 + (z - b) ** 2 > (r * 1.05) ** 2 for a, b, r in slabs):
            blades(k, x, z, 0.08, k.turf, 4)


def crazy(k):
    bed(k, k.dye("Joint", "6B5B45"))
    sites = [(x, z) for _, x, z in scattered(k, 15, 0.5)]
    shades = [k.dye(f"Flag {i}", c) for i, c in enumerate(("B5AD9C", "A08E74", "8E8F92", "C3B79F"))]
    for i, (x, z) in enumerate(sites):
        # The ground nearest this flag's middle, within the hexagon.
        rim = []
        for n in range(40):
            a = n * math.tau / 40
            far = 0.0
            while far < 0.5:
                px, pz = x + math.cos(a) * far, z + math.sin(a) * far
                mine = (px - x) ** 2 + (pz - z) ** 2
                if not inside(px, pz, 0.47) or any((px - u) ** 2 + (pz - v) ** 2 < mine for u, v in sites):
                    break
                far += 0.004
            rim.append((x + math.cos(a) * max(0, far - 0.011), z + math.sin(a) * max(0, far - 0.011)))
        mat = shades[i % 4]
        top = [base["P"](px, 0.148, pz) for px, pz in rim]
        k.c.face(top, mat)
        for n in range(40):
            a, b = rim[n], rim[(n + 1) % 40]
            k.c.face([base["P"](a[0], 0.148, a[1]), base["P"](b[0], 0.148, b[1]), base["P"](b[0], 0.11, b[1]), base["P"](a[0], 0.11, a[1])], mat)
    verge(k)


def sleepers(k):
    square(k, k.stone[1])
    for i in range(130):
        x, z = 0.96 * ((i * 0.754877) % 1) - 0.48, 0.96 * ((i * 0.569840) % 1) - 0.48
        k.blob((x, 0.124, z), (0.026, 0.016, 0.022), k.stone, 1)
    for r in range(4):
        z = -0.375 + r * 0.25
        k.block((0, 0.135, z), (0.92, 0.06, 0.155), k.timber, 0.016)
        for x in (-0.38, 0.38):
            k.lathe((x, 0.163, z), [(0, 0.02), (0.008, 0.017), (0.009, 0.002)], k.iron)


def decking(k):
    square(k, k.timber[1], border(k, k.timber[0], lambda x, z: k.blob((x, 0.142, z), (0.012, 0.006, 0.012), k.brass, 1, 0)))
    for r in range(8):
        z = -0.42 + r * 0.12
        k.block((0, 0.128, z), (0.62, 0.035, 0.11), k.plank, 0.008)
        for dz in (-0.03, 0.0, 0.03):
            k.block((0, 0.146, z + dz), (0.60, 0.003, 0.006), k.timber[2], 0.001)


def slates(k):
    blue = [k.dye(f"Slate {i}", c, 0.6) for i, c in enumerate(("4B5563", "5A6472", "414A57", "5F6166"))]
    square(k, k.dye("Slate joint", "2E3238"), lambda x: [k.block((x, 0.125, -0.4 + i * 0.16), (0.155, 0.045, 0.148), k.linen, 0.018) for i in range(6)])
    for r in range(5):
        cuts = (-0.31, -0.06 + 0.12 * (r % 2), 0.31) if r % 2 else (-0.31, -0.13, 0.12, 0.31)
        for a, b in zip(cuts, cuts[1:]):
            k.block(((a + b) / 2, 0.122, (r - 2) * 0.194), (b - a - 0.012, 0.03 + 0.006 * k.rng.random(), 0.182), blue, 0.008)


pieces |= {f"ground-{name}": crafted(draw) for name, draw in {
    "dirt": dirt, "stone": stone, "gravel": gravel, "grass": grass, "meadow": meadow, "clover": clover,
    "long-grass": long_grass, "sand": sand, "cobble": cobble, "brick": brick, "planks": planks,
    "terracotta": terracotta, "victorian": victorian, "edged-brick": edged_brick, "herringbone": herring,
    "marble": marbled, "log-rounds": log_rounds, "stepping-stones": stepping, "crazy-paving": crazy,
    "sleepers": sleepers, "decking": decking, "slate": slates,
}.items()}


def chunk(k, y=0.0, high=0.3, reach=0.5, turf=True):
    """A cut of land: turf over earth with stones showing in its sides."""
    k.lathe((0, y, 0), [(0, reach * 0.9), (0.04, reach), (high, reach * 0.98), (high + 0.001, 0.01)], k.earth, 6)
    for i in range(16):
        a = i * 2.4
        far = reach * 0.93 / max(abs(math.cos(a - math.pi / 6 - n * math.pi / 3)) for n in range(6)) * 0.93
        k.blob((math.cos(a) * far, y + 0.05 + (i * 0.37 % 1) * high * 0.6, math.sin(a) * far), (0.045, 0.03, 0.045), k.stone, 1)
    if turf:
        k.lathe((0, y + high - 0.05, 0), [(0, reach), (0.02, reach * 1.04), (0.06, reach * 1.03), (0.075, reach * 0.96), (0.076, 0.01)], k.turf[0], 6)
        for i, x, z in scattered(k, round(95 * reach), reach * 0.94):
            blades(k, x, z, 0.075, k.turf, 4, y=y + high + 0.02)


def arrow(k, y, way):
    """A turned brass arrow, `way` up or down."""
    tip = y + 0.20 * way
    k.rod((0, y - 0.19 * way, 0), (0, y + 0.05 * way, 0), 0.055, k.brass, 24)
    k.rod((0, y + 0.03 * way, 0), (0, tip + 0.03 * way, 0), 0.15, k.brass, 32, 0.004)


def raise_land(k):
    chunk(k)
    arrow(k, 0.66, 1)


def lower_land(k):
    chunk(k)
    arrow(k, 0.66, -1)


def pool(k, y, reach):
    water = k.dye("Pool", "3E8FA8", 0.2)
    k.lathe((0, y, 0), [(0, reach), (0.02, reach), (0.021, 0.01)], water, 6)
    for r in (0.45, 0.72):
        k.path([(math.cos(a) * reach * r, y + 0.021, math.sin(a) * reach * r * 0.9) for a in (0.4 + i * 0.13 for i in range(14))], [0.001] + [0.006] * 12 + [0.001], k.linen[2], 6)


def boulder(k):
    chunk(k, high=0.16, turf=False)
    pool(k, 0.16, 0.48)
    for x, z, r, h in ((-0.03, -0.04, 0.28, 0.34), (0.22, 0.12, 0.15, 0.16), (-0.25, 0.16, 0.12, 0.11)):
        k.blob((x, 0.17 + h * 0.5, z), (r, h, r * 0.9), k.stone, 3, 0.22)
    k.blob((-0.05, 0.50, -0.05), (0.15, 0.05, 0.13), k.turf, 2, 0.2)


def water_land(k):
    chunk(k, high=0.24)
    pool(k, 0.262, 0.36)
    for i in range(14):
        a = i * math.tau / 14
        k.blob((math.cos(a) * 0.36, 0.275, math.sin(a) * 0.34), (0.06, 0.035, 0.05), k.stone, 2)


def mountain(k):
    chunk(k, high=0.2)
    snow = k.dye("Snow", "F2F3F0")
    for x, z, r, h in ((-0.04, -0.06, 0.32, 0.74), (0.21, 0.10, 0.19, 0.42), (-0.25, 0.14, 0.15, 0.3)):
        turn = x * 9
        k.lathe((x, 0.19, z), [(0, r), (h * 0.3, r * 0.76), (h * 0.55, r * 0.46), (h * 0.8, r * 0.2), (h, 0.01)], k.stone, 7, turn)
        k.lathe((x, 0.19 + h * 0.62, z), [(0, r * 0.43), (h * 0.19, r * 0.22), (h * 0.40, 0.006)], snow, 7, turn)


def pine(k):
    """The game's own pine, after `pine` in `src/canopy.rs`."""
    greens = [k.dye(f"Fir {i}", c) for i, c in enumerate(("4C7D5C", "5E9068", "3F6E54"))]
    k.lathe((0, 0, 0), [(0, 0.30), (0.12, 0.21), (0.5, 0.17), (3.1, 0.04)], k.timber[0])
    for tier, (y, reach, boughs) in enumerate(((1.03, 1.22, 7), (1.56, 1.02, 6), (2.05, 0.81, 6), (2.50, 0.60, 5), (2.90, 0.40, 4))):
        for b in range(boughs):
            a = math.tau * (b + 0.5 * (tier % 2)) / boughs + 0.13 * math.sin(b * 2.9 + tier)
            c, s = math.cos(a), math.sin(a)
            count = round(300 * reach ** 0.7)
            for n in range(count):
                # Leaves over a plump bough that narrows and droops to its end.
                h = 1 - (n + 0.5) / count * 2
                r, t = math.sqrt(1 - h * h), n * 2.39996
                out = 0.58 + 0.52 * r * math.cos(t)
                slim = 1.15 - 0.62 * out
                across = reach * 2.4 / boughs * r * math.sin(t) * slim
                up = (0.23 + 0.105 * reach) * h * slim - 0.42 * reach * out * out
                at = (c * out * reach - s * across, y + up + 0.1 * reach, s * out * reach + c * across)
                k.leaf_at(at, (c * r * math.cos(t) - s * r * math.sin(t), h + 0.25, s * r * math.cos(t) + c * r * math.sin(t)), 0.15, greens)
    for n in range(170):
        h, t = 1 - (n + 0.5) / 85, n * 2.39996
        r = math.sqrt(max(0, 1 - h * h))
        slim = 0.2 * (1 - 0.4 * h)
        k.leaf_at((math.cos(t) * r * slim, 3.24 + h * 0.3, math.sin(t) * r * slim), (math.cos(t) * r, h + 0.2, math.sin(t) * r), 0.13, greens)


pieces |= {
    "land-raise": crafted(raise_land),
    "land-lower": crafted(lower_land),
    "land-level": crafted(chunk),
    "land-boulder": crafted(boulder),
    "land-water": crafted(water_land),
    "land-mountain": crafted(mountain),
    "pine-tree": crafted(pine),
    "young-pine": crafted(pine),
}
pieces |= {
    "fruit-apple": fruiting("apple-tree", (0.80, 0.20, 0.14)),
    "fruit-pear": fruiting("pear-tree", (0.90, 0.74, 0.24)),
}
interior = (root / "src/farm/catalogue.rs").read_text(encoding="utf-8")
for key, path in re.findall(r'^\s+(?:\.\.)?(?:stand|surface|top|hangs|rug|divider|pit|e)\("([\w-]+)", "([\w/-]+)",', interior, re.M):
    pieces[f"home-{key}"] = model(path)
for finish in re.findall(r'\("((?:floor|walls)-[\w-]+)",', interior):
    # "floor-planter" is furniture, not a floor.
    pieces.setdefault(f"home-{finish}", model(f"home/{finish}"))

hedge_manifest = root / "web/workspace/hedge-kit.json"
if hedge_manifest.exists():
    pieces |= {item["key"]: model(item["model"]) for item in json.loads(hedge_manifest.read_text(encoding="utf-8"))["assets"]}

if __name__ == "__main__":
    out.mkdir(exist_ok=True)
    # Keys after `--` render just those.
    wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else list(pieces)
    if wanted == ["home"]:
        wanted = [key for key in pieces if key.startswith("home-")]
    for key in wanted:
        render(key, pieces[key])
    print(f"rendered {len(wanted)} build pictures")
