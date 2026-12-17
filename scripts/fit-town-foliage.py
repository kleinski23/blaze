"""Fit reduced supplier meshes to the yard, preserving UVs and embedded base colour."""
from pathlib import Path

import bpy
import numpy as np

root = Path(__file__).resolve().parents[1]


def source(name, tint):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(root / "target" / f"{name}-source.glb"))
    obj = bpy.context.object
    mat = obj.data.materials[0]
    shader = mat.node_tree.nodes["Principled BSDF"]
    # The original surface normals no longer match the simplified geometry.
    for key, value in (("Normal", None), ("Roughness", 0.94), ("Metallic", 0.0)):
        socket = shader.inputs[key]
        for link in list(socket.links):
            mat.node_tree.links.remove(link)
        if value is not None:
            socket.default_value = value
    mat.use_backface_culling = False
    image = shader.inputs["Base Color"].links[0].from_node.image
    rgba = np.empty(len(image.pixels), dtype=np.float32)
    image.pixels.foreach_get(rgba)
    rgba.reshape(-1, 4)[:, :3] *= tint
    image.pixels.foreach_set(rgba.clip(0, 1))
    image.pack()
    return obj


def export(path):
    bpy.ops.export_scene.gltf(filepath=str(root / "assets/farm" / path), export_format="GLB",
                              export_image_format="JPEG", export_animations=False)


source("oak", (1.32, 1.42, 1.12))
export("oak-tree.glb")
