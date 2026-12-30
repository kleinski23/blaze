"""Original modular boxwood, in metres. Run with headless Blender 5.3.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-hedge-kit.py
    blender -b --factory-startup --python-exit-code 1 -P scripts/model-hedge-kit.py -- 1x2

X follows the run, Blender Z is up. All pivots are footprint-centred at ground level.
Metre-grid modules use soft, overlapping foliage instead of clipped box silhouettes.
"""
import json
import math
import random
import runpy
import sys
import subprocess
from pathlib import Path

import bpy
import bmesh
import numpy as np
from mathutils import Vector, noise

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets/farm/yard"
REVIEW = ROOT / "target/hedge-kit"
flora = runpy.run_path(str(Path(__file__).with_name("model-flora.py")))
Clump, material = flora["Clump"], flora["material"]
SPECS = {
    **{f"1x{n}": (n, 1, f"Boxwood hedge 1×{n}") for n in range(1, 5)},
    "arch": (4, 3, "Boxwood archway"),
    "wall": (2, 2, "Boxwood wall"),
    "trellis": (2, 2, "Boxwood trellis wall"),
}


def face(clump, corners, mat, normal):
    points = [Vector(p) for p in corners]
    if (points[1] - points[0]).cross(points[2] - points[0]).dot(normal) < 0:
        points.reverse()
    clump.face(points, mat)


def palette():
    return [material(f"Boxwood {i}", colour) for i, colour in enumerate(
        ("354D2B", "466232", "536F38", "64813E", "76914A"))]


def living_material():
    existing = bpy.data.materials.get("Hedge living undergrowth")
    if existing:
        return existing
    size = 512
    rng = np.random.default_rng(5198)
    pixels = np.ones((size, size, 4), np.float32)
    pixels[:, :, :3] = (0.15, 0.235, 0.095)
    pixels[:, :, :3] *= rng.uniform(0.88, 1.12, (size, size, 1))
    for _ in range(1050):
        x, y = rng.uniform(0, size, 2)
        long, wide = rng.uniform(7, 15), rng.uniform(3, 6)
        angle = rng.uniform(0, math.tau)
        radius = math.ceil(long + 1)
        yy, xx = np.mgrid[-radius:radius + 1, -radius:radius + 1]
        u, v = xx * math.cos(angle) + yy * math.sin(angle), -xx * math.sin(angle) + yy * math.cos(angle)
        mask = (u / long) ** 2 + (v / wide) ** 2 <= 1
        colour = np.array((0.28, 0.40, 0.17)) * rng.uniform(0.70, 1.35)
        tone = (0.9 + 0.15 * u / long)[:, :, None]
        patch = colour * tone
        patch *= np.where(abs(v)[:, :, None] < 0.35, 1.12, 1)
        py, px = (yy + int(y)) % size, (xx + int(x)) % size
        pixels[py[mask], px[mask], :3] = patch[mask]
    image = bpy.data.images.new("Original boxwood leaf wash", size, size, alpha=False)
    image.pixels.foreach_set(pixels.ravel())
    image.pack()
    mat = material("Hedge living undergrowth", "FFFFFF", 0.93)
    mat["matte"] = False
    tree = mat.node_tree
    tex = tree.nodes.new("ShaderNodeTexImage")
    tex.image = image
    tex.extension = "REPEAT"
    tree.links.new(tex.outputs["Color"], tree.nodes["Principled BSDF"].inputs["Base Color"])
    return mat


def oval_leaf(clump, center, along, normal, half, mat):
    normal = normal.normalized()
    along = (along - normal * along.dot(normal)).normalized()
    across = normal.cross(along)
    ring = []
    for i in range(6):
        t = i * math.tau / 6
        ring.append(center + along * (math.cos(t) * half)
                    + across * (math.sin(t) * half * 0.47)
                    - normal * (abs(math.cos(t)) * 0.004))
    middle = center + normal * 0.005
    for i in range(6):
        face(clump, [middle, ring[i], ring[(i + 1) % 6]], mat, normal)


def foliage_mesh(clump, obj, greens, seed, density=110):
    mesh = obj.data
    mesh.calc_loop_triangles()
    rng = random.Random(seed)
    core = living_material()
    for poly in mesh.polygons:
        clump.face([obj.matrix_world @ mesh.vertices[i].co for i in poly.vertices], core)
    triangles = list(mesh.loop_triangles)
    for tri in triangles:
        points = [obj.matrix_world @ mesh.vertices[i].co for i in tri.vertices]
        normal = (points[1] - points[0]).cross(points[2] - points[0]).normalized()
        if normal.z < -0.6:
            continue
        area = (points[1] - points[0]).cross(points[2] - points[0]).length / 2
        count = int(area * density + rng.random())
        for _ in range(count):
            u, v = rng.random(), rng.random()
            if u + v > 1:
                u, v = 1 - u, 1 - v
            center = points[0] + (points[1] - points[0]) * u + (points[2] - points[0]) * v
            center += normal * rng.uniform(0.012, 0.034)
            center.z = max(0.055, center.z)
            tangent = normal.orthogonal().normalized()
            other = normal.cross(tangent)
            angle = rng.uniform(0, math.tau)
            along = tangent * math.cos(angle) + other * math.sin(angle)
            leaf_normal = (normal + along * rng.uniform(-0.4, 0.4)).normalized()
            oval_leaf(clump, center, along, leaf_normal, rng.uniform(0.032, 0.053), greens[rng.choice([1, 1, 2, 2, 3])])
    bpy.data.objects.remove(obj, do_unlink=True)


def box(clump, length, height, greens, decorated=False):
    rng = random.Random(680)
    made = []
    def crown(at, scale):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=1, location=at)
        obj = bpy.context.object
        obj.scale = scale
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        made.append(obj)
    count = max(2, math.ceil(length / 0.55))
    rows = max(1, math.ceil((height - 0.4) / 0.7))
    for row in range(rows):
        z = 0.51 if rows == 1 else 0.48 + row * (height - 1.0) / (rows - 1)
        for i in range(count):
            x = -length / 2 + 0.33 + i * (length - 0.66) / (count - 1)
            crown((x, rng.uniform(-0.025, 0.025), z + rng.uniform(-0.03, 0.03)),
                  (0.44, (0.355 if decorated else 0.425) * rng.uniform(0.94, 1.02), 0.56 * rng.uniform(0.94, 1.04)))
    crown((0, 0, height / 2 + 0.015), (max(0.32, length / 2 - 0.04), 0.29, height / 2 + 0.025))
    bpy.ops.object.select_all(action="DESELECT")
    for obj in made:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = made[0]
    bpy.ops.object.join()
    obj = bpy.context.object
    remesh = obj.modifiers.new("Continuous living crowns", "REMESH")
    remesh.mode, remesh.voxel_size = "VOXEL", 0.085
    bpy.ops.object.modifier_apply(modifier=remesh.name)
    smooth = obj.modifiers.new("Soft growth", "SMOOTH")
    smooth.factor, smooth.iterations = 0.7, 3
    bpy.ops.object.modifier_apply(modifier=smooth.name)
    for vertex in obj.data.vertices:
        world = obj.matrix_world @ vertex.co
        direction = vertex.normal.normalized()
        vertex.co += direction * noise.noise(world * 9.0 + Vector((3, 5, 8))) * 0.023
        vertex.co.z = max(-obj.location.z, vertex.co.z)
    foliage_mesh(clump, obj, greens, 801)


def arch(clump, greens):
    curve = [(math.cos(math.pi - i * math.pi / 24), 1.4 + math.sin(math.pi - i * math.pi / 24)) for i in range(25)]
    outline = [(-2, 0), (-1, 0), *curve, (1, 0), (2, 0), (2, 3), (-2, 3)]
    count = len(outline)
    vertices = [(x, side * 0.435, z) for side in (-1, 1) for x, z in outline]
    faces = [list(range(count)), list(reversed(range(count, count * 2)))]
    for i in range(count):
        j = (i + 1) % count
        faces.append([i, i + count, j + count, j])
    mesh = bpy.data.meshes.new("Living arch crown")
    mesh.from_pydata(vertices, [], faces)
    obj = bpy.data.objects.new("Living arch crown", mesh)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bevel = obj.modifiers.new("Soft grown edges", "BEVEL")
    bevel.width, bevel.segments = 0.13, 3
    bpy.ops.object.modifier_apply(modifier=bevel.name)
    for vertex in obj.data.vertices:
        vertex.co += vertex.normal * noise.noise(vertex.co * 8 + Vector((8, 3, 5))) * 0.017
        vertex.co.z = max(0, vertex.co.z)
    foliage_mesh(clump, obj, greens, 317, density=65)


def trellis(clump):
    wood = material("Cedar trellis", "A48A60")
    def rail(a, b, y, wide=0.022):
        a, b = Vector((a[0], y, a[1])), Vector((b[0], y, b[1]))
        side = (b - a).cross(Vector((0, 1, 0))).normalized() * wide
        face(clump, [a - side, b - side, b + side, a + side], wood, Vector((0, -1 if y < 0 else 1, 0)))
    for y in (-0.5, 0.5):
        for slope in (-1, 1):
            for intercept in (-0.5, 0, 0.5, 1, 1.5, 2, 2.5):
                ends = []
                for x in (-0.93, 0.93):
                    z = slope * x + intercept
                    if 0.07 <= z <= 1.93:
                        ends.append((x, z))
                for z in (0.07, 1.93):
                    x = (z - intercept) / slope
                    if -0.93 <= x <= 0.93:
                        ends.append((x, z))
                if len(ends) == 2:
                    rail(*ends, y)
        for a, b in [((-0.94, 0.04), (0.94, 0.04)), ((-0.94, 1.96), (0.94, 1.96)),
                     ((-0.96, 0.04), (-0.96, 1.96)), ((0.96, 0.04), (0.96, 1.96))]:
            rail(a, b, y, 0.025)


def build(key):
    length, height, _ = SPECS[key]
    c, greens = Clump(), palette()
    if key == "arch":
        arch(c, greens)
    else:
        box(c, length, height, greens, key == "trellis")
        if key == "trellis":
            trellis(c)
    c.build("hedge-module-" + key)
    obj = bpy.context.scene.objects["hedge-module-" + key]
    mesh = obj.data
    uv = mesh.uv_layers.new(name="Leaf wash")
    for poly, slot in zip(mesh.polygons, c.slots):
        poly.use_smooth = not c.mats[slot].name.startswith("Cedar")
        normal = poly.normal
        axes = (0, 2) if abs(normal.y) > 0.5 else (1, 2) if abs(normal.x) > 0.5 else (0, 1)
        for loop in poly.loop_indices:
            vertex = mesh.vertices[mesh.loops[loop].vertex_index].co
            uv.data[loop].uv = (vertex[axes[0]], vertex[axes[1]])
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.000001)
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    paint = bpy.data.materials.get("Flora paint")
    if paint:
        paint.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.72
    return obj


def measure(obj):
    bpy.context.view_layer.update()
    points = [obj.matrix_world @ Vector(p) for p in obj.bound_box]
    low = [min(p[i] for p in points) for i in range(3)]
    high = [max(p[i] for p in points) for i in range(3)]
    obj.data.calc_loop_triangles()
    return {"min": low, "max": high, "size": [high[i] - low[i] for i in range(3)],
            "triangles": len(obj.data.loop_triangles), "materials": len(obj.data.materials)}


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    REVIEW.mkdir(parents=True, exist_ok=True)
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else list(SPECS)
    unknown = set(wanted) - set(SPECS)
    if unknown:
        raise ValueError(f"Unknown hedge modules: {sorted(unknown)}")
    report = {}
    for key in wanted:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        obj = build(key)
        obj["hedge_footprint"] = [SPECS[key][0], 1]
        obj["hedge_stack_height"] = SPECS[key][1] if key == "arch" else SPECS[key][1] - 0.2
        obj["hedge_module_version"] = 2
        obj["hedge_foliage_overhang"] = 0.20
        path = ASSETS / f"hedge-module-{key}.glb"
        bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", export_yup=True, export_extras=True)
        bpy.ops.wm.read_factory_settings(use_empty=True)
        bpy.ops.import_scene.gltf(filepath=str(path))
        obj = next(o for o in bpy.context.scene.objects if o.type == "MESH")
        report[key] = actual = measure(obj)
        expected = [SPECS[key][0], 1, SPECS[key][1]]
        limits = [(-expected[0] / 2 - 0.20, expected[0] / 2 + 0.20), (-0.70, 0.70), (0, expected[2] + 0.20)]
        assert all(actual["min"][i] >= low - 0.0001 and actual["max"][i] <= high + 0.0001 for i, (low, high) in enumerate(limits)), (key, actual)
        assert actual["min"][2] >= -0.0001 and actual["materials"] <= 2, (key, actual)
        assert actual["triangles"] <= 16000, (key, actual)
        print("HEDGE", key, json.dumps(actual))
    manifest = {"version": 2, "blender": "5.3", "source": "scripts/model-hedge-kit.py", "units": "metres",
                "origin": "footprint centre, ground level", "up": "+Y in GLB", "run": "+X", "joins": "Nominal metre grid with up to 0.20 m of soft foliage overlap",
                "provenance": "Original procedural geometry authored in headless Blender; no external models or textures.",
                "assets": [{"key": "hedge-module-" + key, "model": "yard/hedge-module-" + key,
                            "name": name, "footprint": [length, 1], "height": height, "stack_height": height if key == "arch" else height - 0.2, "foliage_overhang": 0.20,
                            "collision_role": "two side piers and curved lintel" if key == "arch" else "full rectangular hedge",
                            "collision_status": "game collision: rotated core footprints; arch piers leave the passage open"}
                           for key, (length, height, name) in SPECS.items()]}
    (ROOT / "web/workspace/hedge-kit.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    (REVIEW / "geometry-report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


    subprocess.run(["node", str(ROOT / "scripts/world.mjs"), "export-town-assets"], cwd=ROOT, check=True)
    icons = runpy.run_path(str(Path(__file__).with_name("render-build-icons.py")))
    for key in wanted:
        name = "hedge-module-" + key
        icons["render"](name, icons["model"]("yard/" + name))
    if len(wanted) == 1:
        key = wanted[0]
        icons["render"]("hero", icons["model"]("yard/hedge-module-" + key), 720, REVIEW / "hero.webp")
    else:
        def review_scene():
            def put(key, x, z, above=0):
                before = set(bpy.context.scene.objects)
                bpy.ops.import_scene.gltf(filepath=str(ASSETS / f"hedge-module-{key}.glb"))
                for obj in set(bpy.context.scene.objects) - before:
                    if obj.parent is None:
                        obj.location += Vector((x, -z, above))
            x = -6
            for n in range(1, 5):
                put(f"1x{n}", x + n / 2, 0)
                x += n + 0.8
            put("arch", -3.5, 4)
            put("wall", 0.5, 4)
            put("trellis", 3.7, 4)
            for above in (0, 0.8, 1.6):
                put("1x2", -3, -3.3, above)
            put("1x2", 1, -3.3)
            put("1x2", 3, -3.3)
            put("1x1", 4.5, -3.3)
        icons["render"]("kit", review_scene, 1440, REVIEW / "preview.webp")
        bpy.ops.wm.save_as_mainfile(filepath=str(REVIEW / "hedge-kit.blend"))


if __name__ == "__main__":
    main()
