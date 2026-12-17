"""Build the plants that grow in the beds: six strains at three stages, all low poly.

Flowering plants are the Tripo strain models, thinned out. Seedlings and young plants are
made here from serrated fan leaves, coloured to match the strain they will become.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-crops.py
"""
import sys
from math import cos, pi, radians, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

root = Path(__file__).resolve().parents[1]
strains = root / "assets/farm/strains"
crops = root / "assets/farm/crops"
FLOWERING_TRIS, TEXTURE, HEIGHT = 5000, 512, 0.66
LEAF = {"coastal-mist": (0.30, 0.49, 0.28), "orchard-amber": (0.60, 0.56, 0.12),
        "dusk-bloom": (0.14, 0.35, 0.30), "tide-citrus": (0.42, 0.62, 0.12),
        "berry-hollow": (0.22, 0.30, 0.22), "pine-ridge": (0.16, 0.37, 0.37)}
# Strains whose older stages come from model-cannabis.py; only their seedlings are made here.
SEEDLING_ONLY = {"filipino": (0.20, 0.42, 0.26), "hang-krarok": (0.43, 0.49, 0.22)}
UP = Vector((0, 0, 1))


def grain(height, width, seed):
    """Soft mottling plus fine tooth, around 1."""
    rng = np.random.default_rng(seed)
    soft = rng.random((height // 8 + 2, width // 8 + 2))
    soft = soft.repeat(8, 0).repeat(8, 1)[:height, :width]
    for axis in (0, 1):
        soft = sum(np.roll(soft, shift, axis) for shift in range(-3, 4)) / 7
    return 1 + (soft - 0.5) * 0.30 + (rng.random((height, width)) - 0.5) * 0.14


def material(name, pixels):
    height, width, _ = pixels.shape
    image = bpy.data.images.new(name, width, height, alpha=True)
    rgba = np.ones((height, width, 4), dtype=np.float32)
    rgba[..., :3] = pixels.clip(0, 1)
    image.pixels.foreach_set(rgba.ravel())
    image.pack()
    result = bpy.data.materials.new(name)
    result.use_nodes = True
    result.use_backface_culling = False
    shader = result.node_tree.nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = 0.8
    node = result.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    result.node_tree.links.new(node.outputs["Color"], shader.inputs["Base Color"])
    return result


def leaf_skin(name, color):
    """Midrib and side veins over a grained leaf; u runs across, v from stalk to tip."""
    size = 128
    u, v = np.meshgrid(np.linspace(-1, 1, size), np.linspace(0, 1, size))
    vein = np.clip(1 - np.abs(u) * 22, 0, 1) * 0.55
    side = np.clip(1 - np.abs(((v * 7 - np.abs(u) * 2.4) % 1) - 0.5) * 9, 0, 1) * 0.22
    shade = grain(size, size, 7) * (0.82 + 0.3 * v + 0.12 * np.abs(u))
    pixels = np.array(color)[None, None] * shade[..., None]
    pixels += (vein + side)[..., None] * np.array((0.22, 0.26, 0.10))
    return material(name, pixels)


class Plant:
    def __init__(self):
        self.points, self.faces, self.uvs, self.slots = [], [], [], []

    def face(self, corners, uvs, slot):
        start = len(self.points)
        self.points += corners
        self.faces.append(range(start, start + len(corners)))
        self.uvs.append(uvs)
        self.slots.append(slot)

    def leaflet(self, base, direction, length, droop, width=0.17):
        """A toothed blade folded along its midrib."""
        side = direction.cross(UP).normalized()
        steps, previous = 6, None
        for step in range(steps + 1):
            t = step / steps
            spine = base + direction * (length * t) - UP * (droop * length * t * t)
            wide = length * width * sin(pi * min(t * 0.92 + 0.06, 1)) * (1 - t ** 3)
            tooth = 1.0 if step % 2 else 0.68
            edge = [spine + side * (sign * wide * tooth) + UP * (wide * 0.5) for sign in (-1, 1)]
            row = (edge[0], spine, edge[1], t)
            if previous:
                a, b, c, before = previous
                self.face([a, b, row[1], row[0]], [(0, before), (0.5, before), (0.5, t), (0, t)], 0)
                self.face([b, c, row[2], row[1]], [(0.5, before), (1, before), (1, t), (0.5, t)], 0)
            previous = row

    def fan(self, base, heading, length, leaflets, lift=0.25, droop=0.35, width=0.17, spread=34, taper=0.16):
        out = Vector((cos(heading), sin(heading), lift)).normalized()
        hub = base + out * length * 0.35
        self.stem(base, hub, 0.004, 0.003)
        for index in range(leaflets):
            turn = (index - (leaflets - 1) / 2) * radians(spread)
            aim = Matrix.Rotation(turn, 3, "Z") @ out
            self.leaflet(hub, aim, length * (1 - taper * abs(index - (leaflets - 1) / 2)), droop,
                         width)

    def stem(self, start, end, thick, thin, sides=5):
        along = (end - start).normalized()
        across = along.orthogonal().normalized()
        def ring(center, radius, index):
            angle = index * 2 * pi / sides
            return center + (Matrix.Rotation(angle, 3, along) @ across) * radius
        for index in range(sides):
            self.face([ring(start, thick, index), ring(start, thick, index + 1),
                       ring(end, thin, index + 1), ring(end, thin, index)],
                      [(0.46, 0), (0.54, 0), (0.54, 1), (0.46, 1)], 0)

    def build(self, name, skin):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], [list(f) for f in self.faces])
        layer = mesh.uv_layers.new()
        loop = 0
        for uvs in self.uvs:
            for uv in uvs:
                layer.data[loop].uv = uv
                loop += 1
        mesh.materials.append(skin)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        return obj


def seedling(plant):
    """Round seed leaves low down, one pair of fingered fans, then a tuft at the tip."""
    top = Vector((0, 0, 0.12))
    plant.stem(Vector(), top, 0.009, 0.006)
    for side in (0, pi):
        aim = Vector((cos(side), sin(side), 0.12)).normalized()
        plant.leaflet(Vector((0, 0, 0.035)), aim, 0.05, 0.1, 0.34)
    for side in (pi / 2, -pi / 2):
        plant.fan(Vector((0, 0, 0.085)), side, 0.13, 5, 0.3, 0.3, 0.11, 46, 0.24)
    for side in (0.2, pi + 0.2):
        plant.fan(top, side, 0.085, 5, 0.7, 0.25, 0.11, 38, 0.25)


def young(plant):
    plant.stem(Vector(), Vector((0, 0, 0.34)), 0.016, 0.007)
    for node, (height, size) in enumerate(((0.07, 0.17), (0.15, 0.18), (0.23, 0.15),
                                           (0.30, 0.11))):
        for side in (0, pi):
            plant.fan(Vector((0, 0, height)), side + node * pi / 2 + 0.3, size, 7 if size > 0.14
                      else 5)
    for side in range(3):
        plant.fan(Vector((0, 0, 0.335)), side * 2 * pi / 3, 0.08, 3, 0.9)


def export(name):
    bpy.ops.export_scene.gltf(filepath=str(crops / (name + ".glb")), export_format="GLB",
                              export_yup=True)


def flowering(strain):
    bpy.ops.import_scene.gltf(filepath=str(strains / (strain + ".glb")))
    obj = next(o for o in bpy.context.scene.objects if o.type == "MESH")
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    top = max(v.co.z for v in obj.data.vertices)
    obj.data.transform(Matrix.Scale(HEIGHT / top, 4))
    # UV seams split vertices; weld them or the leaves shatter as they are reduced.
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=1e-4)
    bpy.ops.object.mode_set(mode="OBJECT")
    tris = sum(len(p.vertices) - 2 for p in obj.data.polygons)
    squeeze = obj.modifiers.new("Low", "DECIMATE")
    squeeze.ratio = FLOWERING_TRIS / tris
    bpy.ops.object.modifier_apply(modifier="Low")
    for node in obj.data.materials[0].node_tree.nodes:
        if node.type == "TEX_IMAGE":
            image = node.image
            if image.size[0] > TEXTURE:
                image.scale(TEXTURE, TEXTURE)
            pixels = np.empty(len(image.pixels), dtype=np.float32)
            image.pixels.foreach_get(pixels)
            pixels = pixels.reshape(image.size[1], image.size[0], 4)
            pixels[..., :3] *= grain(image.size[1], image.size[0], 11)[..., None]
            image.pixels.foreach_set(pixels.clip(0, 1).ravel())
            image.pack()


# `-- --seedlings` rebuilds only the seedlings.
only_seedlings = "--seedlings" in sys.argv
crops.mkdir(exist_ok=True)
for strain, color in (LEAF | SEEDLING_ONLY).items():
    for stage, grow in (("seedling", seedling), ("young", young)):
        if stage != "seedling" and (only_seedlings or strain in SEEDLING_ONLY):
            continue
        bpy.ops.wm.read_factory_settings(use_empty=True)
        plant = Plant()
        grow(plant)
        # New growth is paler than the leaves it becomes.
        tone = [min(1, c * 1.2) for c in color] if stage == "seedling" else color
        plant.build(stage, leaf_skin(f"{strain}-{stage}", tone))
        export(f"{strain}-{stage}")
    if only_seedlings or strain in SEEDLING_ONLY:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    flowering(strain)
    export(f"{strain}-flowering")
