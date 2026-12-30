"""The farm's built structures, gates, arches and clipped hedges, with painted-on grain.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-fixtures.py -- [name ...]

Positions are the game's own: x right, y up, z toward the front. `src/farm/build.rs`
places what goes in `assets/farm/fixtures`, `src/farm/yard.rs` what goes in `yard`.
Each family of surface (wood, stone, metal, leaf, solar cell) shares one small texture,
tinted by the colour on the corners, so grain costs one material and not one per shade.
"""
import math
import runpy
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

here = Path(__file__)
base = runpy.run_path(str(here.with_name("model-buildings.py")))
Kit, material, assets, glow, P = (base[n] for n in ("Kit", "material", "assets", "glow", "P"))
craft = runpy.run_path(str(here.with_name("craft.py")))
Kit = craft["kit"](base)

SIDE = 128
# Roughness and metalness of each family.
SURFACE = {"wood": (0.82, 0.0), "stone": (0.95, 0.0), "metal": (0.38, 0.75),
           "leaf": (0.78, 0.0), "cell": (0.16, 0.35), "plain": (0.85, 0.0)}
FAMILY = {"Timber": "wood", "Plank": "wood", "Masonry": "stone", "Black": "metal",
          "Warm": "metal", "Silver": "metal", "Sprig": "leaf", "Ivy": "leaf",
          "Solar": "cell"}


def noise(cells, seed):
    """Smooth noise that tiles: `cells` lumps across the picture."""
    grid = np.random.default_rng(seed).random((cells, cells))
    at = np.arange(SIDE) * cells / SIDE
    low = at.astype(int)
    f = at - low
    f = f * f * (3 - 2 * f)
    high = (low + 1) % cells
    rows = grid[low] * (1 - f)[:, None] + grid[high] * f[:, None]
    return rows[:, low] * (1 - f) + rows[:, high] * f


def picture(family):
    v, u = np.mgrid[0:SIDE, 0:SIDE] / SIDE
    fine = noise(32, 3)
    if family == "wood":
        wave = v * 11 + noise(4, 5) * 2.2
        lines = np.abs(np.sin(wave * math.pi)) ** 0.25
        shade = 0.70 + 0.26 * lines + 0.10 * (fine - 0.5)
        for cu, cv in ((0.22, 0.3), (0.7, 0.76)):
            d = np.hypot((u - cu) * 0.55, v - cv)
            shade -= 0.3 * np.clip(1 - d / 0.07, 0, 1)
    elif family == "stone":
        shade = 0.72 + 0.34 * noise(6, 7) + 0.20 * (fine - 0.5)
        crack = np.abs(noise(5, 11) - 0.5)
        shade -= 0.22 * np.clip(1 - crack / 0.03, 0, 1)
    elif family == "metal":
        streak = np.repeat(noise(64, 13)[:, :1], SIDE, axis=1)
        shade = 0.82 + 0.20 * streak + 0.14 * (noise(5, 17) - 0.5)
    elif family == "leaf":
        shade = 0.68 + 0.42 * noise(12, 19) + 0.16 * (fine - 0.5)
    elif family == "cell":
        # Dark silicon, fine fingers and the bright gaps between cells.
        shade = 0.20 + 0.08 * u + 0.03 * (fine - 0.5)
        shade = np.where((v * 16) % 1 < 0.12, shade + 0.1, shade)
        shade = np.where(((u * 2) % 1 < 0.035) | ((v * 2) % 1 < 0.035), 1.0, shade)
        shade = np.where(np.abs((u * 2) % 1 - 0.52) < 0.016, 0.7, shade)
    else:
        return None
    shade = np.clip(shade, 0, 1)
    image = bpy.data.images.new(f"{family} grain", SIDE, SIDE, alpha=False)
    pixels = np.ones((SIDE, SIDE, 4), np.float32)
    pixels[:, :, :3] = shade[:, :, None]
    image.pixels.foreach_set(pixels.ravel())
    image.pack()
    return image


def surfaced(family):
    mat = bpy.data.materials.new(f"Grained {family}")
    mat.use_nodes = True
    mat.use_backface_culling = False
    tree = mat.node_tree
    shader = tree.nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value, shader.inputs["Metallic"].default_value = SURFACE[family]
    colour = tree.nodes.new("ShaderNodeVertexColor")
    colour.layer_name = "Color"
    image = picture(family)
    if image is None:
        tree.links.new(colour.outputs["Color"], shader.inputs["Base Color"])
        return mat
    texture = tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    mix = tree.nodes.new("ShaderNodeMix")
    mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    tree.links.new(colour.outputs["Color"], mix.inputs["A"])
    tree.links.new(texture.outputs["Color"], mix.inputs["B"])
    tree.links.new(mix.outputs["Result"], shader.inputs["Base Color"])
    return mat


def export(clump, name, folder):
    """The still faces as one mesh, each moving part as another, to one file."""
    made = {}
    total = laid(clump, name, name, (0, 0, 0), made)
    for i, (label, pivot, part) in enumerate(getattr(clump, "parts", [])):
        total += laid(part, label, f"{name}-{i}", pivot, made)
    (assets / folder).mkdir(exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(assets / folder / f"{name}.glb"), export_format="GLB")
    print("triangles", name, total)


def laid(clump, name, mesh_name, pivot, made):
    """One object about `pivot`: grain laid along each face's longest edge."""
    mesh = bpy.data.meshes.new(mesh_name)
    mesh.from_pydata(clump.points, [], [list(f) for f in clump.faces])
    paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
    uv = mesh.uv_layers.new()
    used = []
    uvs = getattr(clump, "uvs", {})
    for index, (poly, slot) in enumerate(zip(mesh.polygons, clump.slots)):
        mat = clump.mats[slot]
        # Lamps and water keep their own material: the game tells them apart by name.
        lit = mat.name.startswith(("Lit", "Water"))
        family = None if lit else FAMILY.get(mat.name.split()[0], "plain")
        if not lit:
            mat_out = made.get(family) or made.setdefault(family, surfaced(family))
        else:
            mat_out = mat
        if mat_out not in used:
            used.append(mat_out)
            mesh.materials.append(mat_out)
        poly.material_index = used.index(mat_out)
        corners = [mesh.vertices[i].co for i in poly.vertices]
        edges = [b - a for a, b in zip(corners, corners[1:] + corners[:1])]
        along = max(edges, key=lambda e: e.length).normalized()
        across = poly.normal.cross(along)
        scale = 5.5 if family == "cell" else 1.7
        colour = (1.0, 1.0, 1.0, 1.0) if lit else tuple(mat.diffuse_color)
        for n, (loop, corner) in enumerate(zip(poly.loop_indices, corners)):
            paint.data[loop].color = colour
            if index in uvs:
                # glTF counts v from the top; flip it so the game reads it as written.
                u, v = uvs[index][n]
                uv.data[loop].uv = (u, 1 - v)
            else:
                uv.data[loop].uv = (corner.dot(along) * scale, corner.dot(across) * scale)
    craft["finish"](clump, mesh, lambda mat: mat.name.startswith(("Lit", "Water")), clump.wooden)
    mesh.transform(Matrix.Translation(-P(*pivot)))
    piece = bpy.data.objects.new(name, mesh)
    piece.location = P(*pivot)
    bpy.context.scene.collection.objects.link(piece)
    mesh.calc_loop_triangles()
    return len(mesh.loop_triangles)


# Shared parts.

def leaf(k, at, size, mats):
    a, lift = k.rng.uniform(0, math.tau), k.rng.uniform(-0.5, 0.9)
    tip = P(*at) + Vector((math.cos(a), math.sin(a), lift)).normalized() * size
    k.c.blade(P(*at), tip, size * 0.36, k.pick(mats))


def bush(k, at, radii, leaves, mats=None):
    """A clipped mass: a solid heart under a coat of single leaves."""
    mats = mats or k.ivy
    k.blob(at, [r * 0.86 for r in radii], mats[1], 2, 0.1)
    for _ in range(leaves):
        d = Vector([k.rng.gauss(0, 1) for _ in range(3)]).normalized()
        point = [c + d[i] * radii[i] * k.rng.uniform(0.86, 1.04) for i, c in enumerate(at)]
        leaf(k, point, k.rng.uniform(0.055, 0.09), mats)


def vine(k, points, leaves, blooms=0):
    k.path(points, [0.022] * len(points), k.timber, 5)
    for a, b in zip(points, points[1:]):
        for i in range(leaves):
            t = (i + k.rng.random()) / leaves
            at = [a[j] + (b[j] - a[j]) * t + k.rng.uniform(-0.06, 0.06) for j in range(3)]
            leaf(k, at, k.rng.uniform(0.07, 0.11), k.ivy)
        for _ in range(blooms):
            t = k.rng.random()
            at = [a[j] + (b[j] - a[j]) * t + k.rng.uniform(-0.07, 0.07) for j in range(3)]
            k.blob(at, (0.035, 0.03, 0.035), k.bloom, 1, 0.3)


def lantern(k, at, size=1.0):
    x, y, z = at
    s = size
    k.block((x, y, z), (0.11 * s, 0.14 * s, 0.11 * s), k.glass, 0.02)
    for dx in (-1, 1):
        for dz in (-1, 1):
            k.block((x + dx * 0.062 * s, y, z + dz * 0.062 * s), (0.018 * s, 0.17 * s, 0.018 * s), k.iron, 0.004)
    k.block((x, y - 0.09 * s, z), (0.16 * s, 0.035 * s, 0.16 * s), k.iron, 0.01)
    k.lathe((x, y + 0.075 * s, z), [(0, 0.12 * s), (0.07 * s, 0.035 * s), (0.1 * s, 0.02 * s)], k.iron, 4, math.pi / 4)


def pier(k, x, z, width, height, courses):
    """A pier of dressed stones, joints staggered, with a cap."""
    tall = height / courses
    for i in range(courses):
        y = tall * (i + 0.5)
        swap = i % 2
        for side in (-1, 1):
            size = (width * 0.49, tall * 0.93, width) if not swap else (width, tall * 0.93, width * 0.49)
            off = (side * width * 0.25, 0) if not swap else (0, side * width * 0.25)
            k.block((x + off[0], y, z + off[1]), [s * k.rng.uniform(0.95, 1.04) for s in size], k.stone, 0.025)
    k.block((x, height + 0.035, z), (width * 1.3, 0.07, width * 1.3), k.stone, 0.022)


def arc(k, cx, cy, radius, thick, depth, mats, count, start=0.0, end=math.pi):
    for i in range(count):
        a = start + (end - start) * (i + 0.5) / count
        wide = radius * (end - start) / count
        k.block((cx + math.cos(a) * radius, cy + math.sin(a) * radius, 0),
                (thick, wide * 0.92, depth * k.rng.uniform(0.94, 1.05)), mats, 0.022, roll=a)


def panel(k, at, width, depth, tilt, columns=3):
    """A framed solar panel tipped toward the front."""
    x, y, z = at

    def on(u, v, lift=0.0):
        return (x + u, y - v * math.sin(tilt) + lift * math.cos(tilt),
                z + v * math.cos(tilt) + lift * math.sin(tilt))

    k.block(on(0, 0), (width, 0.035, depth), k.silver, 0.01, pitch=tilt)
    wide = (width - 0.05) / columns
    for i in range(columns):
        u = -(width - 0.05) / 2 + wide * (i + 0.5)
        k.block(on(u, 0, 0.022), (wide - 0.012, 0.012, depth - 0.05), k.cell, 0.003, pitch=tilt)


# Structures, built about the middle of one hex.

def cedar_post(k):
    k.lathe((0, 0, 0), [(0, 0.12), (0.035, 0.11), (0.06, 0.085)], k.stone, 9)
    k.block((0, 0.31, 0), (0.12, 0.58, 0.12), k.timber[2], 0.022)
    k.block((0, 0.615, 0), (0.155, 0.04, 0.155), k.timber[0], 0.012)
    k.lathe((0, 0.63, 0), [(0, 0.085), (0.075, 0.012)], k.plank, 4, math.pi / 4)
    for y in (0.2, 0.44):
        k.block((0, y, 0), (0.135, 0.028, 0.135), k.iron, 0.006)


def cedar_rail(k):
    """Runs from 0 to 1 along x, for the game to stretch to the next post."""
    for y in (0.2, 0.44):
        k.block((0.5, y, 0), (1.0, 0.09, 0.05), k.plank, 0.016)
        for x in (0.14, 0.9):
            k.rod((x, y, -0.036), (x, y, 0.036), 0.012, k.iron, 6)
    for x in (0.34, 0.66):
        k.block((x, 0.31, 0.034), (0.13, 0.42, 0.024), k.timber, 0.012)
        k.lathe((x, 0.52, 0.034), [(0, 0.08), (0.06, 0.006)], k.timber, 4, math.pi / 4)


def solar_lantern(k):
    k.lathe((0, 0, 0), [(0, 0.16), (0.05, 0.15), (0.08, 0.105)], k.stone, 10)
    k.lathe((0, 0.08, 0), [(0, 0.085), (0.05, 0.06), (0.1, 0.075), (0.13, 0.04)], k.timber, 10)
    k.rod((0, 0.2, 0), (0, 0.6, 0), 0.028, k.iron, 8, 0.022)
    for y in (0.34, 0.56):
        k.lathe((0, y, 0), [(0, 0.03), (0.015, 0.044), (0.03, 0.03)], k.brass, 8)
    for side in (-1, 1):
        k.path([(side * 0.02, 0.45, 0), (side * 0.1, 0.52, 0), (side * 0.11, 0.6, 0)], [0.011] * 3, k.iron, 5)
    lantern(k, (0, 0.71, 0), 1.35)
    k.rod((0, 0.84, 0), (0, 0.89, 0), 0.015, k.brass, 6)
    panel(k, (0, 0.9, 0), 0.24, 0.2, 0.32, 2)


def solar_battery(k):
    for x in (-0.2, 0.2):
        k.block((x, 0.03, 0), (0.09, 0.06, 0.42), k.timber, 0.015)
    for i in range(5):
        k.block((0, 0.075, -0.16 + i * 0.08), (0.56, 0.028, 0.072), k.plank, 0.008)
    k.block((0, 0.23, -0.01), (0.46, 0.28, 0.28), k.teal, 0.035)
    k.block((0, 0.385, -0.01), (0.49, 0.035, 0.31), k.iron, 0.012)
    for x in (-0.235, 0.235):
        for z in (-0.155, 0.135):
            k.block((x, 0.23, z), (0.035, 0.3, 0.035), k.silver, 0.008)
            for y in (0.12, 0.34):
                k.blob((x, y, z + 0.022), (0.011, 0.011, 0.008), k.brass, 1, 0)
    # Face plate: a dial, charge lights and cooling slots.
    k.block((0, 0.235, 0.138), (0.34, 0.17, 0.014), k.silver, 0.006)
    k.rod((-0.09, 0.245, 0.14), (-0.09, 0.245, 0.158), 0.052, k.brass, 12)
    k.rod((-0.09, 0.245, 0.155), (-0.09, 0.245, 0.162), 0.04, k.cream, 12)
    k.block((-0.078, 0.258, 0.165), (0.008, 0.05, 0.005), k.iron, 0.001, roll=-0.7)
    for i in range(3):
        k.block((0.02 + i * 0.05, 0.275, 0.148), (0.028, 0.028, 0.014), k.charge, 0.006)
        k.block((0.07, 0.228 - i * 0.026, 0.147), (0.13, 0.009, 0.006), k.iron, 0.002)
    for x, paint in ((-0.15, k.red[0]), (-0.06, k.iron)):
        k.rod((x, 0.4, -0.08), (x, 0.45, -0.08), 0.022, k.brass, 8)
        k.path([(x, 0.45, -0.08), (x - 0.06, 0.5, -0.1), (x - 0.13, 0.36, -0.13), (x - 0.1, 0.1, -0.2)],
               [0.012] * 4, paint, 6)
    # The panel rides a bracket over the back half.
    for x in (-0.2, 0.2):
        k.rod((x, 0.39, -0.1), (x, 0.62, -0.1), 0.017, k.silver, 7)
        k.rod((x, 0.4, 0.09), (x, 0.55, 0.02), 0.012, k.silver, 6)
    panel(k, (0, 0.62, -0.03), 0.68, 0.46, 0.45)


def led(k, lit):
    k.lathe((0, 0, 0), [(0, 0.17), (0.08, 0.15), (0.14, 0.1)], k.stone, 10)
    k.rod((0, 0.1, 0), (0, 1.25, 0), 0.04, k.silver, 8, 0.032)
    for y in (0.17, 0.62, 1.05):
        k.lathe((0, y, 0), [(0, 0.045), (0.035, 0.045)], k.iron, 8)
    k.path([(0.04, 0.12, 0.02), (0.05, 0.6, 0.03), (0.04, 1.2, 0.02)], [0.009] * 3, k.iron, 5)
    for side in (-1, 1):
        k.rod((0, 1.08, 0), (side * 0.22, 1.24, 0), 0.014, k.iron, 6)
    k.block((0, 1.29, 0), (0.76, 0.06, 0.26), k.iron, 0.02)
    for i in range(9):
        k.block((-0.32 + i * 0.08, 1.335, 0), (0.035, 0.04, 0.22), k.silver, 0.008)
    for x in (-0.385, 0.385):
        k.block((x, 1.255, 0), (0.025, 0.1, 0.27), k.silver, 0.008)
    for z in (-0.065, 0.065):
        k.block((0, 1.245, z), (0.7, 0.03, 0.07), k.led_glass if lit else k.stone[0], 0.008)


def led_light(k):
    led(k, True)


def led_light_off(k):
    led(k, False)


# Outdoor pieces, 2 by 1 unless said, the way running through along z.

def farm_gate(k):
    for side in (-1, 1):
        x = side * 0.8
        k.lathe((x, 0, 0), [(0, 0.19), (0.09, 0.17), (0.14, 0.12)], k.stone, 9)
        k.block((x, 0.92, 0), (0.17, 1.72, 0.17), k.timber, 0.03)
        k.block((x, 1.8, 0), (0.23, 0.05, 0.23), k.timber[0], 0.015)
        # The leaf stands swung open behind its post.
        swing = 1.15
        step = Vector((-side * math.cos(swing), 0, -math.sin(swing)))
        yaw = math.atan2(-step.z, step.x)

        def along(d, y):
            return (x + step.x * d, y, step.z * d)

        for y in (0.24, 0.52, 0.8):
            k.block(along(0.4, y), (0.62, 0.085, 0.045), k.plank, 0.014, yaw=yaw)
        for d in (0.13, 0.7):
            k.block(along(d, 0.55), (0.07, 0.78, 0.06), k.timber, 0.016, yaw=yaw)
        k.rod(along(0.15, 0.24), along(0.68, 0.8), 0.028, k.plank, 6)
        for y in (0.24, 0.8):
            k.block(along(0.17, y), (0.2, 0.03, 0.062), k.iron, 0.005, yaw=yaw)
        k.rod((x - side * 0.02, 1.45, 0), (x - side * 0.3, 1.78, 0), 0.035, k.timber, 6)
    k.block((0, 1.86, 0), (1.95, 0.11, 0.13), k.timber, 0.03)
    for x in (-0.22, 0.22):
        k.rod((x, 1.8, 0), (x, 1.66, 0), 0.008, k.iron, 5)
    k.block((0, 1.55, 0), (0.62, 0.22, 0.05), k.plank, 0.02)
    k.block((0, 1.55, 0.028), (0.54, 0.15, 0.012), k.timber[0], 0.006)
    for i in range(5):
        leaf(k, (0, 1.56, 0.045), 0.085, k.ivy)
    lantern(k, (-0.55, 1.66, 0))


def iron_gate(k):
    for side in (-1, 1):
        x = side * 0.8
        pier(k, x, 0, 0.27, 1.55, 8)
        k.blob((x, 1.72, 0), (0.09, 0.09, 0.09), k.stone[1], 2, 0)
        swing = 1.2
        step = Vector((-side * math.cos(swing), 0, -math.sin(swing)))

        def along(d, y, hinge=side * 0.66):
            return (hinge + step.x * d, y, step.z * d)

        for y in (0.14, 0.36, 1.15):
            k.rod(along(0, y), along(0.6, y), 0.017, k.iron, 6)
        for i in range(6):
            d = 0.03 + i * 0.11
            top = 1.24 + 0.16 * (i / 5)
            k.rod(along(d, 0.1), along(d, top), 0.011, k.iron, 5)
            k.lathe(along(d, top), [(0, 0.012), (0.035, 0.028), (0.1, 0.002)], k.brass, 4)
        for i in range(10):
            a = i * math.tau / 10
            b = (i + 1) * math.tau / 10
            k.rod(along(0.3 + math.cos(a) * 0.11, 0.76 + math.sin(a) * 0.11),
                  along(0.3 + math.cos(b) * 0.11, 0.76 + math.sin(b) * 0.11), 0.009, k.iron, 4)
        lantern(k, (x, 1.93, 0), 0.9)
    points = [(math.cos(math.pi * i / 16) * 0.8, 1.72 + math.sin(math.pi * i / 16) * 0.5, 0) for i in range(17)]
    k.path(points, [0.022] * 17, k.iron, 6)
    k.path([(x * 0.84, y - 0.13, 0) for x, y, _ in points], [0.014] * 17, k.iron, 5)
    for x, y, _ in points[2:-2:2]:
        k.rod((x, y, 0), (x * 0.84, y - 0.13, 0), 0.01, k.iron, 4)
    k.blob((0, 2.27, 0), (0.06, 0.08, 0.04), k.brass, 1, 0)


def moon_gate(k):
    cy, radius = 0.98, 0.83
    arc(k, 0, cy, radius + 0.09, 0.17, 0.3, k.stone, 26, -1.15, math.pi + 1.15)
    for row in range(9):
        y = 0.11 + row * 0.22
        inner = math.sqrt(max(0.0, (radius + 0.17) ** 2 - (y - cy) ** 2)) if abs(y - cy) < radius + 0.17 else 0.0
        for side in (-1, 1):
            start, end = max(inner, 0.03), 1.04
            if end - start < 0.09:
                continue
            count = max(1, round((end - start) / 0.27))
            wide = (end - start) / count
            for i in range(count):
                k.block((side * (start + wide * (i + 0.5)), y, 0), (wide * 0.94, 0.205, 0.22), k.plaster, 0.02)
    for i in range(15):
        x = -1.05 + i * 0.15
        for z, lean in ((0.1, 0.55), (-0.1, -0.55)):
            k.block((x, 2.11, z), (0.14, 0.045, 0.28), k.tile, 0.016, pitch=lean)
        k.rod((x - 0.075, 2.21, 0), (x + 0.07, 2.21, 0), 0.042, k.tile, 7)
    k.block((0, 0.03, 0), (1.0, 0.06, 0.42), k.stone, 0.02)
    vine(k, [(0.95, 0.05, 0.17), (0.93, 0.8, 0.17), (0.72, 1.5, 0.18), (0.3, 1.96, 0.19)], 34, 6)


def stone_arch(k):
    for side in (-1, 1):
        pier(k, side * 0.76, 0, 0.32, 1.35, 6)
    arc(k, 0, 1.4, 0.76, 0.27, 0.3, k.stone, 13)
    k.block((0, 2.18, 0), (0.19, 0.34, 0.36), k.stone[3], 0.035)
    for side in (-1, 1):
        k.rod((side * 0.62, 1.2, 0.17), (side * 0.62, 1.2, 0.29), 0.013, k.iron, 6)
        lantern(k, (side * 0.62, 1.05, 0.29), 0.95)
    vine(k, [(-0.9, 0.05, 0.14), (-0.86, 0.9, 0.19), (-0.7, 1.7, 0.18), (-0.3, 2.11, 0.17), (0.3, 2.13, 0.12)], 30, 3)
    vine(k, [(0.93, 0.05, -0.14), (0.86, 0.9, -0.19), (0.66, 1.75, -0.17)], 24)


def vine_pergola(k):
    for x in (-0.78, 0.78):
        for z in (-0.3, 0.3):
            k.block((x, 0.05, z), (0.19, 0.1, 0.19), k.stone, 0.025)
            k.block((x, 1.02, z), (0.095, 1.95, 0.095), k.timber, 0.018)
            k.rod((x, 1.66, z), (x * 0.66, 1.98, z), 0.028, k.timber, 5)
    for z in (-0.3, 0.3):
        k.block((0, 2.02, z), (1.98, 0.11, 0.08), k.plank, 0.022)
    for i in range(9):
        k.block((-0.86 + i * 0.215, 2.11, 0), (0.055, 0.075, 0.9), k.timber, 0.016)
    for x in (-0.78, 0.78):
        for y in (0.45, 0.95, 1.45):
            k.block((x, y, 0), (0.035, 0.035, 0.6), k.plank, 0.008)
        vine(k, [(x, 0.05, -0.26), (x * 1.05, 0.7, 0.0), (x * 0.97, 1.4, -0.12), (x, 2.1, 0.05)], 20, 2)
    for z in (-0.28, 0.04, 0.3):
        vine(k, [(-0.9, 2.15, z), (-0.3, 2.19, -z), (0.3, 2.17, z), (0.9, 2.16, -z)], 26)
    for x, z in ((-0.45, 0.2), (0.05, -0.18), (0.5, 0.14)):
        for i in range(12):
            r = 0.055 * (1 - i / 15)
            k.blob((x + k.rng.uniform(-r, r), 1.99 - i * 0.017, z + k.rng.uniform(-r, r)),
                   (0.028, 0.028, 0.028), k.grape, 1, 0)
    k.rod((0, 2.08, 0), (0, 1.9, 0), 0.008, k.iron, 5)
    lantern(k, (0, 1.79, 0))


def hedge_arch(k):
    for side in (-1, 1):
        k.block((side * 0.78, 0.07, 0), (0.42, 0.14, 0.5), k.stone, 0.035)
        for i in range(6):
            bush(k, (side * 0.78, 0.32 + i * 0.24, 0), (0.22, 0.2, 0.25), 75)
    for i in range(11):
        a = math.pi * i / 10
        bush(k, (math.cos(a) * 0.78, 1.55 + math.sin(a) * 0.55, 0), (0.2, 0.2, 0.23), 65)
    for i in range(36):
        a = k.rng.uniform(0, math.pi)
        far = 0.78 + k.rng.uniform(-0.14, 0.18)
        k.blob((math.cos(a) * far, 1.55 + math.sin(a) * far * 0.72, k.rng.choice((-0.24, 0.24))),
               (0.038, 0.034, 0.028), k.bloom[1] if i % 3 else k.bloom[0], 1, 0.3)


def garden_door(k):
    """A door in a length of garden wall; solid, so it stays shut."""
    wall = [k.clay, material("Fired brick", "A85A36"), material("Pale brick", "C47D4E")]
    for row in range(10):
        y = 0.08 + row * 0.16
        offset = 0.13 if row % 2 else 0.0
        x = -0.98 - offset
        while x < 0.98:
            lo, hi = max(x, -0.98), min(x + 0.26, 0.98)
            x += 0.26
            if y < 1.66 and hi > -0.45 and lo < 0.45:
                lo, hi = (lo, -0.45) if lo < -0.45 else (0.45, hi)
            if hi - lo > 0.05:
                k.block(((lo + hi) / 2, y, 0), (hi - lo - 0.014, 0.146, 0.24), wall, 0.02)
    k.block((0, 1.66, 0), (2.04, 0.08, 0.34), k.stone, 0.025)
    for i in range(13):
        k.lathe((-0.93 + i * 0.155, 1.7, 0), [(0, 0.085), (0.06, 0.05), (0.09, 0.01)], k.stone, 6)
    for i in range(5):
        x = -0.31 + i * 0.155
        top = 1.18 + math.sqrt(max(0.0, 0.39 ** 2 - x * x))
        k.block((x, (0.1 + top) / 2, 0.02), (0.146, top - 0.1, 0.09), k.teal, 0.016)
    arc(k, 0, 1.18, 0.45, 0.13, 0.32, k.stone, 9)
    for side in (-1, 1):
        pier(k, side * 0.45, 0, 0.14, 1.14, 5)
    for y in (0.4, 1.05):
        k.block((-0.12, y, 0.075), (0.5, 0.05, 0.016), k.iron, 0.005)
        for x in (-0.32, -0.16, 0.0):
            k.blob((x, y, 0.088), (0.015, 0.015, 0.01), k.iron, 1, 0)
    for i in range(10):
        a, b = i * math.tau / 10, (i + 1) * math.tau / 10
        k.rod((0.19 + math.cos(a) * 0.055, 0.78 + math.sin(a) * 0.055, 0.095),
              (0.19 + math.cos(b) * 0.055, 0.78 + math.sin(b) * 0.055, 0.095), 0.01, k.brass, 4)
    k.blob((0.19, 0.84, 0.085), (0.024, 0.024, 0.018), k.brass, 1, 0)
    k.block((0, 0.04, 0.2), (0.86, 0.08, 0.3), k.stone, 0.025)
    lantern(k, (0.69, 1.3, 0.22))
    k.rod((0.69, 1.42, 0.11), (0.69, 1.42, 0.22), 0.012, k.iron, 5)
    vine(k, [(-0.86, 0.05, 0.14), (-0.78, 0.8, 0.15), (-0.9, 1.4, 0.15), (-0.55, 1.72, 0.17), (-0.05, 1.76, 0.18)], 34, 5)
    for x in (-0.72, 0.75):
        bush(k, (x, 0.17, 0.27), (0.17, 0.16, 0.14), 55, k.leaf)


def hedge_ball(k):
    """1 by 1: a clipped ball on a stem in a terracotta pot."""
    k.lathe((0, 0, 0), [(0, 0.19), (0.3, 0.27), (0.31, 0.3), (0.37, 0.3), (0.375, 0.24)], k.clay, 14)
    k.lathe((0, 0.36, 0), [(0, 0.24), (0.02, 0.03)], k.timber[0], 14)
    k.path([(0, 0.36, 0), (0.03, 0.55, 0), (-0.01, 0.75, 0)], [0.045, 0.038, 0.035], k.timber, 7)
    bush(k, (0, 1.02, 0), (0.33, 0.33, 0.33), 420)
    bush(k, (0, 0.45, 0), (0.17, 0.09, 0.17), 60, k.leaf)


def clipped(k, start, end):
    """A length of clipped hedge along x: lumps of leaf round a dark heart, like the arch."""
    k.block(((start + end) / 2, 0.3, 0), (end - start, 0.54, 0.24), k.ivy[0], 0.08)
    count = max(2, round((end - start) / 0.15))
    step = (end - start) / count
    for i in range(count):
        x = start + step * (i + 0.5)
        for y in (0.19, 0.47):
            bush(k, (x, y + k.rng.uniform(-0.015, 0.015), 0), (0.13, 0.19, 0.21), 46)


def hedge_1x1(k):
    """Half a run, from a hex's middle out to its +X side, like the picket fence. The round
    heart at the middle fills the outside of a corner."""
    for y in (0.19, 0.47):
        bush(k, (0, y, 0), (0.22, 0.2, 0.22), 85)
    clipped(k, 0.0, 0.46)


def hedge_span(k):
    """The longer run a hedge makes to one two hexes off, halfway of it."""
    clipped(k, 0.0, 0.46 * math.sqrt(3))


def hedge_1x2(k):
    clipped(k, -0.92, 0.92)


def hedge_1x3(k):
    clipped(k, -1.38, 1.38)


def hedge_1x5(k):
    clipped(k, -2.3, 2.3)


# The water pipe's picture, and what each tower upgrade bolts on, in model-buildings.py::water_tower's
# own space: the tank stands from y 2.1 to 3.2, the spout on +x, the ladder on +z.

def water_pipe(k):
    k.rod((-0.42, 0.14, 0), (0.42, 0.14, 0), 0.11, k.iron, 14)
    for x in (-0.44, -0.14, 0.14, 0.44):
        k.rod((x - 0.028, 0.14, 0), (x + 0.028, 0.14, 0), 0.15, k.silver, 14)
    k.path([(0.44, 0.14, 0), (0.56, 0.18, 0), (0.6, 0.34, 0)], [0.1, 0.1, 0.1], k.iron, 12)
    k.rod((0.6, 0.33, 0), (0.6, 0.38, 0), 0.14, k.brass, 14)
    k.rod((0, 0.22, 0), (0, 0.36, 0), 0.022, k.brass, 8)
    for a in range(4):
        end = (math.cos(a * math.pi / 2) * 0.1, 0.37, math.sin(a * math.pi / 2) * 0.1)
        k.rod((0, 0.37, 0), end, 0.016, k.red[0], 6)


def water_tower_2(k):
    """A pump house behind, its main climbing to the tank, a gauge and brass hoops."""
    for y in (2.55, 2.82):
        k.lathe((0, y, 0), [(0, 0.8), (0.05, 0.8)], k.brass, 24)
    k.rod((-0.3, 2.66, 0.76), (-0.3, 2.66, 0.84), 0.13, k.brass, 14)
    k.rod((-0.3, 2.66, 0.83), (-0.3, 2.66, 0.855), 0.1, k.cream, 14)
    k.block((-0.27, 2.69, 0.862), (0.012, 0.09, 0.006), k.iron, 0.001, roll=-0.6)
    k.block((0, 0.06, -1.15), (0.9, 0.12, 0.66), k.stone, 0.03)
    k.block((-0.12, 0.36, -1.15), (0.46, 0.48, 0.44), k.teal, 0.04)
    k.gable_roof(-0.12, -1.15, 0.6, 0.56, 0.6, 0.82, k.red, 3, 0.07)
    k.rod((0.24, 0.3, -1.15), (0.24, 0.3, -0.9), 0.1, k.iron, 12)
    k.rod((0.3, 0.3, -1.02), (0.34, 0.3, -1.02), 0.2, k.brass, 18)
    k.path([(0.1, 0.5, -1.1), (0.34, 0.6, -0.98), (0.34, 1.9, -0.84), (0.3, 2.35, -0.72)],
           [0.06] * 4, k.iron, 8)
    for y in (0.95, 1.5):
        k.lathe((0.34, y, -0.92), [(0, 0.085), (0.04, 0.085)], k.brass, 10)


def water_tower_3(k):
    """A second, smaller tank beside, joined to the first, and a weathervane."""
    x, z = -1.45, -0.35
    for dx in (-1, 1):
        for dz in (-1, 1):
            k.path([(x + dx * 0.4, 0, z + dz * 0.4), (x + dx * 0.28, 1.45, z + dz * 0.28)],
                   [0.09, 0.075], k.timber, 7)
            k.blob((x + dx * 0.4, 0.04, z + dz * 0.4), (0.14, 0.07, 0.14), k.stone)
        k.rod((x + dx * 0.37, 0.3, z - 0.37), (x + dx * 0.3, 1.2, z + 0.3), 0.035, k.timber)
    k.block((x, 1.5, z), (0.88, 0.1, 0.88), k.plank, 0.025)
    for i in range(12):
        a = math.tau * i / 12
        k.block((x + math.cos(a) * 0.36, 1.92, z + math.sin(a) * 0.36), (0.07, 0.74, 0.19), k.plank,
                0.025, yaw=-a)
    k.lathe((x, 1.55, z), [(0, 0.33), (0.7, 0.33)], k.timber[1], 12)
    for y in (1.68, 2.14):
        k.lathe((x, y, z), [(0, 0.41), (0.05, 0.41)], k.iron, 20)
    k.lathe((x, 2.3, z), [(0, 0.5), (0.06, 0.48), (0.34, 0.03)], k.red[0], 14)
    k.path([(x + 0.3, 2.2, z), (-0.9, 2.45, -0.25), (-0.66, 2.45, -0.18)], [0.055] * 3, k.iron, 8)
    k.rod((0, 4.45, 0), (0, 4.85, 0), 0.018, k.iron)
    k.block((0.12, 4.74, 0), (0.34, 0.035, 0.012), k.brass, 0.004)
    k.block((0.3, 4.74, 0), (0.08, 0.1, 0.012), k.brass, 0.004, roll=math.pi / 4)
    k.block((-0.09, 4.74, 0), (0.09, 0.12, 0.012), k.brass, 0.004)


TOWER = (water_tower_2, water_tower_3)
# The garden pieces live in model-garden.py, lent the helpers above.
GARDEN = runpy.run_path(str(here.with_name("model-garden.py")), init_globals={
    "math": math, "Vector": Vector, "material": material, "glow": glow, "P": P,
    "leaf": leaf, "bush": bush, "vine": vine, "lantern": lantern,
})
# Fence, wall and gate styles and the themed pieces, lent the same helpers.
THEME = runpy.run_path(str(here.with_name("model-themes.py")), init_globals={
    "math": math, "Vector": Vector, "material": material, "glow": glow, "P": P,
    "leaf": leaf, "bush": bush, "vine": vine, "lantern": lantern, "arc": arc,
    **{name: GARDEN[name] for name in ("pool", "splash", "stream")},
})
THEMES = THEME["PIECES"]
STRUCTURES = (cedar_post, cedar_rail, solar_lantern, solar_battery, led_light, led_light_off, water_pipe)
OUTDOORS = (farm_gate, iron_gate, moon_gate, stone_arch, vine_pergola, hedge_arch, garden_door, hedge_ball)
HEDGES = (hedge_1x1, hedge_span, hedge_1x2, hedge_1x3, hedge_1x5)

wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
for seed, build in enumerate(STRUCTURES + OUTDOORS + TOWER + GARDEN["PIECES"] + HEDGES + THEMES):
    name = build.__name__.replace("_", "-")
    if wanted and name not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    k = Kit(seed + 97)
    k.silver = material("Silver aluminium", "B9C0C2", 0.4)
    k.cell = material("Solar cell", "5E86C8", 0.2)
    k.grape = material("Grape skin", "6A3D78", 0.5)
    k.charge = glow("Lit charge", "8BE36A", 1.6)
    k.led_glass = glow("Lit diodes", "DCEBFF", 1.4)
    if build in THEMES:
        THEME["dress"]()
    build(k)
    export(k.c, name, "fixtures" if build in STRUCTURES else "world" if build in TOWER else "yard")
