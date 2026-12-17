"""The pictures in the build bar, one for each piece.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-build-icons.py

Decorations are read from the catalogue in `src/farm/yard.rs`. The structures the game
builds from blocks are drawn here to match `model` in `src/farm/build.rs`.
"""
import math
import re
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


def render(key, build):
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
    scene.render.resolution_x = scene.render.resolution_y = 144
    scene.render.image_settings.file_format = "WEBP"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.quality = 90
    scene.render.filepath = str(out / f"{key}.webp")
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


def ground_tile(base, bits, size, lift):
    def build():
        block((0, 0.06, 0), (1.0, 0.12, 1.0), base, round_=True)
        for index, (x, z) in enumerate(bits):
            shade = 1.0 + 0.12 * (index % 3 - 1)
            rgb = tuple(min(1.0, c * shade) for c in size[1])
            block((x, 0.12 + lift / 2, z), (size[0], lift, size[0]), rgb, turn=index * 0.7, round_=True)

    return build


RING = [(0, 0)] + [(0.31 * math.cos(i * math.pi / 3), 0.31 * math.sin(i * math.pi / 3)) for i in range(6)]
SCATTER = [(0.42 * math.sqrt(i / 22) * math.cos(i * 2.4), 0.42 * math.sqrt(i / 22) * math.sin(i * 2.4)) for i in range(22)]
pieces |= {
    "ground-dirt": ground_tile((0.56, 0.40, 0.24), SCATTER[::4], (0.07, (0.42, 0.31, 0.20)), 0.02),
    "ground-stone": ground_tile((0.30, 0.27, 0.22), RING, (0.27, (0.62, 0.59, 0.50)), 0.06),
    "ground-gravel": ground_tile((0.48, 0.42, 0.33), SCATTER, (0.1, (0.66, 0.61, 0.52)), 0.05),
    "ground-grass": ground_tile((0.30, 0.46, 0.20), SCATTER, (0.08, (0.40, 0.58, 0.24)), 0.12),
    "ground-meadow": ground_tile((0.34, 0.50, 0.20), SCATTER[::2], (0.09, (0.95, 0.88, 0.55)), 0.09),
    "ground-clover": ground_tile((0.20, 0.38, 0.20), SCATTER, (0.13, (0.30, 0.52, 0.28)), 0.04),
    "ground-long-grass": ground_tile((0.38, 0.45, 0.18), SCATTER, (0.05, (0.58, 0.62, 0.26)), 0.3),
    "ground-sand": ground_tile((0.82, 0.68, 0.44), SCATTER[::5], (0.05, (0.90, 0.82, 0.62)), 0.02),
    "ground-cobble": ground_tile((0.24, 0.20, 0.15), SCATTER[::1][:14], (0.18, (0.46, 0.43, 0.36)), 0.07),
    "ground-brick": ground_tile((0.62, 0.54, 0.42), [(x * 0.25, z * 0.14) for z in (-2, -1, 0, 1, 2) for x in (-1, 0, 1)], (0.13, (0.66, 0.30, 0.20)), 0.04),
    "ground-planks": ground_tile((0.16, 0.10, 0.06), [(x * 0.3, z * 0.2) for z in (-1, 0, 1) for x in (-1, 0, 1)], (0.17, (0.56, 0.36, 0.19)), 0.05),
}


def land(tiers, top, arrow=0):
    def build():
        turf, gold = (0.36, 0.54, 0.22), (0.95, 0.72, 0.28)
        for index, (width, rgb) in enumerate(tiers):
            block((0, 0.11 + index * 0.22, 0), (width, 0.22, width), rgb, round_=True)
        if top:
            block((0, len(tiers) * 0.22 + 0.05, 0), (top, 0.1, top), turf, round_=True)
        if arrow:
            high = len(tiers) * 0.22 + 0.5
            block((0, high, 0), (0.12, 0.36, 0.12), gold)
            for step, width in enumerate((0.36, 0.22, 0.09)):
                block((0, high + arrow * (0.18 + step * 0.08), 0), (width, 0.08, 0.12), gold)

    return build


SOIL, ROCK = (0.45, 0.31, 0.19), (0.46, 0.43, 0.38)
pieces |= {
    "land-raise": land([(1.0, SOIL)], 1.0, arrow=1),
    "land-lower": land([(1.0, SOIL)], 1.0, arrow=-1),
    "land-level": land([(1.0, SOIL)], 1.0),
    "land-boulder": land([(1.0, (0.16, 0.46, 0.62)), (0.7, ROCK), (0.45, ROCK)], 0),
    "land-water": land([(1.0, SOIL), (0.8, (0.16, 0.46, 0.62))], 0),
    "land-mountain": land([(1.0, SOIL), (0.74, ROCK), (0.5, ROCK), (0.28, (0.86, 0.87, 0.88))], 0),
}
pieces |= {
    "fruit-apple": fruiting("apple-tree", (0.80, 0.20, 0.14)),
    "fruit-pear": fruiting("pear-tree", (0.90, 0.74, 0.24)),
}
interior = (root / "src/farm/catalogue.rs").read_text(encoding="utf-8")
for key, path in re.findall(r'^\s+(?:stand|surface|top|hangs|rug)\("([\w-]+)", "([\w/-]+)",', interior, re.M):
    pieces[f"home-{key}"] = model(path)
for finish in re.findall(r'\("((?:floor|walls)-[\w-]+)",', interior):
    pieces[f"home-{finish}"] = model(f"home/{finish}")

out.mkdir(exist_ok=True)
# Keys after `--` render just those.
wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else list(pieces)
if wanted == ["home"]:
    wanted = [key for key in pieces if key.startswith("home-")]
for key in wanted:
    render(key, pieces[key])
print(f"rendered {len(wanted)} build pictures")
