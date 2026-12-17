"""Shrink a Tripo HD export to game size: one mesh, fewer faces, smaller textures.

blender -b -P scripts/reduce-tripo.py -- <in.glb> <out.glb> <faces> <texture-px> [height-m]

With a height, the model is also stood on the ground at that size.
"""
import sys

import bmesh
import bpy
from mathutils import Matrix

source, target, faces, pixels, *height = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=source)
meshes = [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
bpy.context.view_layer.objects.active = meshes[0]
for obj in meshes:
    obj.select_set(True)
if len(meshes) > 1:
    bpy.ops.object.join()
mesh = bpy.context.view_layer.objects.active
world = mesh.matrix_world.copy()
mesh.parent = None
mesh.data.transform(world)
mesh.matrix_world.identity()
if height:
    low = min(v.co.z for v in mesh.data.vertices)
    size = float(height[0]) / (max(v.co.z for v in mesh.data.vertices) - low)
    mesh.data.transform(Matrix.Scale(size, 4) @ Matrix.Translation((0, 0, -low)))
# Weld the UV-seam splits, or reducing opens cracks along them.
welded = bmesh.new()
welded.from_mesh(mesh.data)
bmesh.ops.remove_doubles(welded, verts=welded.verts, dist=1e-5)
welded.to_mesh(mesh.data)
welded.free()
mesh.data.calc_loop_triangles()
reduce = mesh.modifiers.new("Reduce", "DECIMATE")
reduce.ratio = min(1.0, int(faces) / len(mesh.data.loop_triangles))
reduce.use_collapse_triangulate = True
bpy.ops.object.modifier_apply(modifier=reduce.name)
for obj in list(bpy.context.scene.objects):
    if obj != mesh:
        bpy.data.objects.remove(obj, do_unlink=True)
for image in bpy.data.images:
    if image.size[0] > int(pixels):
        image.scale(int(pixels), int(pixels))
        image.pack()
mesh.data.calc_loop_triangles()
print("REDUCED", len(mesh.data.loop_triangles), "triangles")
bpy.ops.export_scene.gltf(filepath=target, export_format="GLB", export_image_format="JPEG",
                          export_yup=True, export_animations=False)
