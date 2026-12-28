"""Takes the pictures that stand behind the football pitch, with the lens focused on the players.

    blender -b --factory-startup --python scripts/render-football-backdrop.py

There are three, each on a drum of its own round `EYE`, so that they slide past one another as the
camera moves: the green by the pitch, nearly sharp; the village, softer; and the hills and sky,
softest. It writes them to assets/farm/football. `src/football/stage.rs` hangs them on the same
drums. The two nearer ones are clear where nothing stands, and are cut in two rows: the half ahead
of the camera over the half behind it.
"""
import math
import random
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets/farm"

# As in stage.rs: where the pictures are seen from (x, z), and how high.
EYE = (0.0, 17.0)
UP = 4.0
# Each drum: how far off it stands, how high it goes, and how many pixels go round it.
DRUMS = {"green": (32.5, 10.0, 6144), "village": (43.0, 16.0, 4096), "hills": (60.0, 40.0, 4096)}
# What is this far off is sharp; everything beyond blurs, more and more. The lens is this wide.
FOCUS = 28.0
LENS = 0.45

random.seed(1998)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


layers = {}
for name in DRUMS:
    layers[name] = bpy.data.collections.new(name)
    scene.collection.children.link(layers[name])


def layer(away):
    """The picture that something this far off belongs in."""
    return layers["green" if away < 37 else "village" if away < 60 else "hills"]


def spot(turn, away):
    """A place `turn` degrees right of straight ahead, in Blender's axes."""
    turn = math.radians(turn)
    return Vector((EYE[0] + away * math.sin(turn), -EYE[1] + away * math.cos(turn), 0.0))


# ---- models -------------------------------------------------------------------------------
kept = {}


def model(name):
    if name not in kept:
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(ASSETS / f"{name}.glb"))
        new = [o for o in bpy.data.objects if o not in before]
        home = bpy.data.collections.new(name)
        for thing in new:
            for old in list(thing.users_collection):
                old.objects.unlink(thing)
            home.objects.link(thing)
        kept[name] = home
    return kept[name]


def place(name, turn, away, face=0.0, size=1.0):
    stand = bpy.data.objects.new(name, None)
    stand.instance_type = "COLLECTION"
    stand.instance_collection = model(name)
    stand.location = spot(turn, away)
    # Models look along the game's +z, which is toward whoever stands at the eye.
    stand.rotation_euler.z = math.radians(-turn + face)
    stand.scale = (size,) * 3
    layer(away).objects.link(stand)


def paint(name, color, rough=0.9, glow=0.0, vertex=False):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    skin = made.node_tree.nodes["Principled BSDF"]
    skin.inputs["Base Color"].default_value = (*color, 1.0)
    skin.inputs["Roughness"].default_value = rough
    skin.inputs["Specular IOR Level"].default_value = 0.1
    if glow:
        skin.inputs["Emission Color"].default_value = (*color, 1.0)
        skin.inputs["Emission Strength"].default_value = glow
    if vertex:
        tint = made.node_tree.nodes.new("ShaderNodeVertexColor")
        tint.layer_name = "Col"
        made.node_tree.links.new(tint.outputs["Color"], skin.inputs["Base Color"])
    return made


def mesh(name, points, faces, material, colors=None):
    made = bpy.data.meshes.new(name)
    made.from_pydata(points, [], faces)
    made.materials.append(material)
    if colors:
        layer = made.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
        for index, color in enumerate(colors):
            layer.data[index].color = (*color, 1.0)
    return made


# ---- trees: the puffs of src/canopy.rs, see doc/art-style.md ------------------------------
LEAF = paint("Leaf", (0.1, 0.3, 0.05), vertex=True)
BARK = paint("Bark", (0.17, 0.084, 0.041))
PUFFS = [
    (-0.02, 0.84, -0.04, 0.40), (-0.44, 0.72, 0.12, 0.42), (0.46, 0.70, -0.12, 0.44),
    (0.08, 0.65, 0.50, 0.42), (0.00, 0.67, -0.52, 0.42), (-0.58, 0.53, -0.20, 0.36),
    (0.58, 0.50, 0.26, 0.33), (-0.30, 0.50, 0.50, 0.30),
]


def smooth(x):
    x = min(max(x, 0.0), 1.0)
    return x * x * (3 - 2 * x)


def tree(cut):
    points, faces, colors = [], [], []
    dark, light = Vector((0.040, 0.150, 0.026)), Vector((0.190, 0.450, 0.050))
    for index, (x, up, z, size) in enumerate(PUFFS):
        turn = cut * 2.1
        x, z = x * math.cos(turn) - z * math.sin(turn), x * math.sin(turn) + z * math.cos(turn)
        middle = Vector((x * 2.0, -z * 1.9, up * 3.55))
        reach = Vector((2.0, 1.9, 3.55 * 0.40)) * size
        for step in range(900):
            angle = step * 2.399963 + index
            y = 1 - (step + 0.5) / 450
            ring = math.sqrt(1 - y * y)
            out = Vector((math.cos(angle) * ring, math.sin(angle) * ring, y))
            side = out.orthogonal().normalized()
            spin = random.random() * math.tau
            along = (side * math.cos(spin) + out.cross(side) * math.sin(spin) + out * random.random()).normalized()
            across = along.cross(out).normalized()
            long = 0.20 + 0.07 * random.random()
            root = out * (0.86 + 0.06 * random.random())
            shade = dark.lerp(light, smooth(0.27 + 0.7 * out.z + 0.42 * (random.random() - 0.5)))
            first = len(points)
            for far, wide in ((0, 0), (0.45, -0.3), (0.85, -0.28), (1, 0), (0.85, 0.28), (0.45, 0.3)):
                at = root + along * long * far + across * long * wide
                points.append(middle + Vector(a * b for a, b in zip(at, reach)))
                colors.append(shade)
            faces.append(tuple(range(first, first + 6)))
    crown = mesh(f"Crown {cut}", points, faces, LEAF, colors)
    points, faces = [], []

    def bough(a, b, wide, thin):
        way = (b - a).normalized()
        u = way.orthogonal().normalized()
        v = way.cross(u)
        first = len(points)
        for at, reach in ((a, wide), (b, thin)):
            for k in range(9):
                points.append(at + (u * math.cos(k * math.tau / 9) + v * math.sin(k * math.tau / 9)) * reach)
        faces.extend((first + k, first + (k + 1) % 9, first + 9 + (k + 1) % 9, first + 9 + k) for k in range(9))

    fork = Vector((0.05, 0.05, 1.3))
    bough(Vector((0, 0, -0.05)), Vector((0.02, 0.02, 0.45)), 0.44, 0.22)
    bough(Vector((0.02, 0.02, 0.45)), fork, 0.22, 0.16)
    for x, up, z, _ in PUFFS:
        bough(fork, Vector((x * 1.9, -z * 1.8, up * 3.5)), 0.12, 0.04)
    home = bpy.data.collections.new(f"tree-{cut}")
    home.objects.link(bpy.data.objects.new("crown", crown))
    home.objects.link(bpy.data.objects.new("wood", mesh(f"Wood {cut}", points, faces, BARK)))
    kept[f"tree-{cut}"] = home


for cut in range(3):
    tree(cut)

# ---- the village --------------------------------------------------------------------------
for name, turn, away, face, size in [
    ("town/church", -62, 58, 10, 1.3),
    ("town/cabin", -51, 46, 8, 1.15),
    ("town/cottage", -39.5, 45, 6, 1.15),
    ("town/townhouse", -28.5, 46, 4, 1.15),
    ("town/bakery", -17, 45, 0, 1.15),
    ("town/pub", -5.5, 46, 0, 1.15),
    ("town/florist", 6, 45, -3, 1.15),
    ("town/general-store", 17.5, 46, -4, 1.15),
    ("town/townhouse", 29, 47, -6, 1.15),
    ("town/cottage", 40, 45, -8, 1.15),
    ("town/cabin", 52, 47, -8, 1.15),
    ("town/church", 66, 62, -14, 1.3),
]:
    place(name, turn, away, face, size)

# On the green, just past the lane: a few trees with gaps to see the village through, and whatever
# people leave about.
for turn, away, size in [
    (-53, 34.5, 1.9), (-31, 35, 1.9), (-12.5, 36, 1.5), (22.5, 35, 1.8), (47, 35, 1.8),
    (-72, 33.5, 2.0), (70, 34, 1.9), (-96, 34, 2.1), (94, 33.5, 2.0), (-124, 34, 1.9), (121, 35, 2.1), (150, 34, 2.0), (-155, 35, 1.9),
]:
    place(f"tree-{random.randrange(3)}", turn, away, random.uniform(0, 360), size)
for name, turn, away, face in [
    ("yard/parasol-table", -24.5, 33, 0), ("yard/parasol-table", 17.6, 33.2, 20), ("yard/cider-barrels", -20.6, 33, 0),
    ("yard/farm-cart", 25.6, 33.4, -30), ("yard/hay-bales", -8.5, 33, 10), ("yard/hay-bales", 38, 33, -12),
    ("yard/flower-bed", -4, 32.8, 0), ("yard/flower-bed", 4.5, 32.8, 0), ("yard/tulip-tub", 0.2, 32.6, 0),
    ("yard/lamp-post", -28.5, 32.8, 0), ("yard/lamp-post", -11.5, 32.8, 0), ("yard/lamp-post", 8.2, 32.8, 0), ("yard/lamp-post", 27.6, 32.8, 0),
    ("yard/hedge-1x5", -41, 34, 0), ("yard/hedge-1x5", 42.5, 34, 0), ("yard/milk-churns", 13.6, 33, 0), ("yard/lavender-row", -46, 33, 0),
    ("yard/picnic-table", -36.6, 33, 15), ("yard/picnic-table", 34.4, 33, -20), ("yard/hedge-1x5", -62, 34, 0), ("yard/hedge-1x5", 60, 34, 0),
    ("yard/hedge-1x5", -84, 33.5, 0), ("yard/hedge-1x5", 82, 33.5, 0), ("yard/hedge-1x5", -110, 33.5, 0), ("yard/hedge-1x5", 108, 33.5, 0),
    ("yard/hay-bales", -90, 33, 0), ("yard/hay-bales", 100, 33, 0),
]:
    place(name, turn, away, face)
# Among the houses.
for turn, away, size in [(-45, 43, 2.0), (-34, 47, 1.9), (-22.7, 47.5, 2.0), (0.4, 47.5, 2.1), (11.7, 47, 1.9), (35, 47, 1.9), (46, 43, 2.1), (-57, 42, 2.0), (59, 42, 2.0)]:
    place(f"tree-{random.randrange(3)}", turn, away, random.uniform(0, 360), size)
# Behind the roofs, then all the way round, thicker where there is no village.
for _ in range(170):
    turn = random.uniform(-180, 180)
    near = 61 if abs(turn) < 72 else 41
    place(f"tree-{random.randrange(3)}", turn, near + random.uniform(0, 45), random.uniform(0, 360), random.uniform(1.7, 3.0))

# Lamps hung in the trees, which are what the lens makes discs of.
BULB = paint("Bulb", (1.0, 0.62, 0.25), glow=22.0)


def add(name, data, at=(0, 0, 0), where=None):
    thing = bpy.data.objects.new(name, data)
    thing.location = at
    (where or scene.collection).objects.link(thing)
    return thing


bpy.ops.mesh.primitive_uv_sphere_add(segments=12, ring_count=8, radius=0.06)
bulb = bpy.context.object.data
bulb.materials.append(BULB)
bpy.data.objects.remove(bpy.context.object)


def hung(a, b, sag, count):
    for k in range(count):
        t = (k + 0.5) / count
        yield a.lerp(b, t) - Vector((0, 0, sag * 4 * t * (1 - t)))


for turn in range(-88, 88, 8):
    high = random.uniform(3.2, 5.0)
    away = random.uniform(41, 47)
    for at in hung(spot(turn, away) + Vector((0, 0, high)), spot(turn + 8, away) + Vector((0, 0, high)), 0.9, 9):
        add("bulb", bulb, at, layer(away))
for _ in range(60):
    add("bulb", bulb, spot(random.uniform(-180, 180), random.uniform(62, 90)) + Vector((0, 0, random.uniform(2, 7))), layers["hills"])

# ---- the land -----------------------------------------------------------------------------
grass = paint("Grass", (0.10, 0.25, 0.045))
nodes, links = grass.node_tree.nodes, grass.node_tree.links
drift = nodes.new("ShaderNodeTexNoise")
drift.inputs["Scale"].default_value = 0.25
place_at = nodes.new("ShaderNodeNewGeometry")
links.new(place_at.outputs["Position"], drift.inputs["Vector"])
blend = nodes.new("ShaderNodeValToRGB")
blend.color_ramp.elements[0].position, blend.color_ramp.elements[1].position = 0.35, 0.65
blend.color_ramp.elements[0].color = (0.075, 0.21, 0.035, 1)
blend.color_ramp.elements[1].color = (0.17, 0.33, 0.06, 1)
links.new(drift.outputs["Fac"], blend.inputs["Fac"])
links.new(blend.outputs["Color"], nodes["Principled BSDF"].inputs["Base Color"])
bpy.ops.mesh.primitive_plane_add(size=900)
bpy.context.object.data.materials.append(grass)
land = [bpy.context.object]
for ring, (away, high, color) in enumerate([(130, 17, (0.10, 0.25, 0.07)), (210, 34, (0.16, 0.31, 0.18)), (320, 52, (0.24, 0.38, 0.34))]):
    hill = paint(f"Hill {ring}", color)
    for k in range(18):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, location=spot(k * 20 + ring * 7 + random.uniform(-5, 5), away))
        mound = bpy.context.object
        land.append(mound)
        wide = away * random.uniform(0.22, 0.34)
        mound.scale = (wide, wide, high * random.uniform(0.6, 1.1))
        mound.data.materials.append(hill)
        for face in mound.data.polygons:
            face.use_smooth = True

for thing in land:
    for old in list(thing.users_collection):
        old.objects.unlink(thing)
    layers["hills"].objects.link(thing)

# ---- light --------------------------------------------------------------------------------
sun = bpy.data.lights.new("Sun", "SUN")
sun.energy, sun.color, sun.angle = 4.2, (1.0, 0.86, 0.66), 0.02
# The way it shines in stage.rs, over the camera's left shoulder.
add("Sun", sun).rotation_euler = Vector((0.659, 0.524, -0.539)).to_track_quat("-Z", "Y").to_euler()

sky = bpy.data.worlds.new("Sky")
scene.world = sky
sky.use_nodes = True
nodes, links = sky.node_tree.nodes, sky.node_tree.links
way = nodes.new("ShaderNodeTexCoord")
split = nodes.new("ShaderNodeSeparateXYZ")
links.new(way.outputs["Generated"], split.inputs["Vector"])
blue = nodes.new("ShaderNodeValToRGB")
blue.color_ramp.elements[0].color = (0.50, 0.74, 0.88, 1)
blue.color_ramp.elements[1].color = (0.05, 0.28, 0.72, 1)
blue.color_ramp.elements[1].position = 0.62
links.new(split.outputs["Z"], blue.inputs["Fac"])
stretch = nodes.new("ShaderNodeVectorMath")
stretch.operation = "MULTIPLY"
stretch.inputs[1].default_value = (1.0, 1.0, 2.6)
links.new(way.outputs["Generated"], stretch.inputs[0])
puffy = nodes.new("ShaderNodeTexNoise")
puffy.inputs["Scale"].default_value = 3.2
puffy.inputs["Detail"].default_value = 3.0
links.new(stretch.outputs["Vector"], puffy.inputs["Vector"])
there = nodes.new("ShaderNodeValToRGB")
there.color_ramp.elements[0].position, there.color_ramp.elements[1].position = 0.50, 0.64
links.new(puffy.outputs["Fac"], there.inputs["Fac"])
cloudy = nodes.new("ShaderNodeMix")
cloudy.data_type = "RGBA"
links.new(there.outputs["Color"], cloudy.inputs["Factor"])
links.new(blue.outputs["Color"], cloudy.inputs["A"])
cloudy.inputs["B"].default_value = (0.98, 0.95, 0.90, 1)
links.new(cloudy.outputs["Result"], nodes["Background"].inputs["Color"])
nodes["Background"].inputs["Strength"].default_value = 0.85

# ---- the camera ---------------------------------------------------------------------------
lens = bpy.data.cameras.new("Eye")
eye = add("Eye", lens, (EYE[0], -EYE[1], UP))
eye.rotation_euler = (math.radians(90), 0, 0)
scene.camera = eye
lens.type = "PANO"
lens.panorama_type = "CENTRAL_CYLINDRICAL"
lens.central_cylindrical_range_u_min = -math.pi
lens.central_cylindrical_range_u_max = math.pi
lens.central_cylindrical_radius = 1.0
lens.clip_end = 2000
lens.dof.use_dof = True
lens.dof.focus_distance = FOCUS
lens.lens = 200
lens.dof.aperture_fstop = lens.lens / 1000 / LENS

scene.render.engine = "CYCLES"
try:
    prefs = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA"):
        prefs.compute_device_type = kind
        prefs.get_devices()
        if any(d.type == kind for d in prefs.devices):
            for device in prefs.devices:
                device.use = device.type == kind
            scene.cycles.device = "GPU"
            break
except Exception as error:
    print("no graphics card:", error)
scene.cycles.samples = 400
scene.cycles.use_denoising = True
scene.cycles.max_bounces = 5
scene.render.resolution_percentage = 100
# The game maps the tones itself.
scene.view_settings.view_transform = "Standard"


def bled(pixels):
    """Colour carried out past every edge, so that none turns dark where it is drawn smaller."""
    color, there = pixels[..., :3] * (pixels[..., 3:] > 0.02), (pixels[..., 3] > 0.02).astype(np.float32)
    for _ in range(8):
        total, count = np.zeros_like(color), np.zeros_like(there)
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            total += np.roll(color * there[..., None], step, axis)
            count += np.roll(there, step, axis)
        new = (there == 0) & (count > 0)
        color[new] = total[new] / count[new][:, None]
        there[new] = 1
    return np.concatenate((color, pixels[..., 3:]), -1)


for name, (reach, tall, wide) in DRUMS.items():
    clear = name != "hills"
    for other, home in layers.items():
        home.hide_render = other != name
    lens.central_cylindrical_range_v_min = -UP / reach
    lens.central_cylindrical_range_v_max = (tall - UP) / reach
    high = round(wide * tall / (math.tau * reach) / 4) * 4
    scene.render.resolution_x, scene.render.resolution_y = wide, high
    scene.render.film_transparent = clear
    settings = scene.render.image_settings
    settings.file_format = "PNG" if clear else "JPEG"
    settings.color_mode = "RGBA" if clear else "RGB"
    settings.quality = 88
    out = ASSETS / "football" / (f"{name}.png" if clear else f"{name}.jpg")
    scene.render.filepath = str(out)
    bpy.ops.render.render(write_still=True)
    if clear:
        taken = bpy.data.images.load(str(out))
        taken.colorspace_settings.name = "Non-Color"
        pixels = bled(np.array(taken.pixels[:], np.float32).reshape(high, wide, 4))
        # Ahead is the middle half. Blender counts rows from the bottom.
        half = wide // 2
        ahead, behind = pixels[:, half // 2:half // 2 + half], np.roll(pixels, half, 1)[:, half // 2:half // 2 + half]
        made = bpy.data.images.new(name, half, high * 2, alpha=True)
        made.alpha_mode = "STRAIGHT"
        made.colorspace_settings.name = "Non-Color"
        made.pixels = np.concatenate((behind, ahead)).ravel()
        made.file_format = "PNG"
        made.filepath_raw = str(out)
        made.save()
    print("wrote", out, wide, high)
