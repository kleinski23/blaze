"""Rebuild the trees, rocks, flowers and shore plants with painted vertex colours and soft light.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-nature.py

It grows them with the shapes in model-flora.py and model-world.py, so run it after either of
those: they write the same files. One mesh and one material to a model keeps drawing cheap.
"""
import math
import random
import runpy
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector, noise

root = Path(__file__).resolve().parents[1]
assets = root / "assets/farm"
world = runpy.run_path(str(Path(__file__).with_name("model-world.py")))
flora = runpy.run_path(str(Path(__file__).with_name("model-flora.py")))
Clump, material, limb = (world[n] for n in ("Clump", "material", "limb"))
UP = Vector((0, 0, 1))
TAU = math.tau


def rgb(hex_color):
    def linear(channel):
        value = int(channel, 16) / 255
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4

    return Vector(linear(hex_color[i:i + 2]) for i in (0, 2, 4))


def mix(a, b, t):
    return a.lerp(b, max(0.0, min(1.0, t)))


def smooth(low, high, value):
    t = max(0.0, min(1.0, (value - low) / (high - low)))
    return t * t * (3 - 2 * t)


def fbm(point, scale, octaves=4):
    total, height, p = 0.0, 0.5, point * scale
    for _ in range(octaves):
        total += noise.noise(p) * height
        p = p * 2.07 + Vector((3.1, 1.7, 9.2))
        height *= 0.5
    return total


class Soft(Clump):
    """A clump whose light is painted on: dark at the foot and deep inside, soft across leaves."""

    def __init__(self, seed=0, foot=0.52):
        super().__init__()
        self.tris = []
        self.around = None
        self.foot = foot
        self.rng_ = random.Random(seed)

    def face(self, corners, mat):
        """Takes model-flora's calls: a flat colour, lit toward the sky or out from `around`."""
        corners = [Vector(c) for c in corners]
        base = Vector(mat.diffuse_color[:3]) * self.rng_.uniform(0.9, 1.1)
        normal = (corners[1] - corners[0]).cross(corners[2] - corners[0])
        if normal.length_squared < 1e-14:
            return
        middle = sum(corners, Vector()) / len(corners)
        out = middle - self.around if self.around is not None else UP
        if normal.dot(out) < 0:
            corners.reverse()
            normal.negate()
        normal.normalize()
        if self.around is not None:
            lights = [((c - self.around).normalized() * 1.4 + normal * 0.5 + UP * 0.35).normalized()
                      for c in corners]
        else:
            lights = [(normal + UP * 0.7).normalized()] * len(corners)
        self.add(corners, [base] * len(corners), lights)

    def add(self, corners, colors, normals):
        for i in range(1, len(corners) - 1):
            pick = (0, i, i + 1)
            self.tris.append(([corners[k] for k in pick], [colors[k] for k in pick], [normals[k] for k in pick]))

    def head(self, center, radius, petals, petal, heart, cup=0.25):
        """Two rows of rounded petals about a domed heart."""
        for row, (size, lift, turn) in enumerate(((1.15, cup * 0.6, 0.0), (0.82, cup * 1.7, 0.5))):
            for i in range(petals):
                angle = (i + turn) * TAU / petals
                out = Vector((math.cos(angle), math.sin(angle), 0))
                side = Vector((-out.y, out.x, 0))
                reach = radius * size * (1.24 + 0.1 * math.sin(angle * 3 + center.x * 32))
                waist = center + (out * 0.55 + UP * lift * 0.45) * reach
                end = center + (out + UP * lift) * reach
                wide = reach * 1.95 / petals + radius * 0.10
                base = Vector(petal.diffuse_color[:3])
                pale = mix(base, Vector((1, 1, 1)), 0.22 + row * 0.12)
                ring = [center, waist - side * wide, end - side * wide * 0.58,
                        end + out * reach * 0.09, end + side * wide * 0.58, waist + side * wide]
                colors = [base * 0.6, base, pale, pale, pale, base]
                self.add(ring, colors, [(UP + out * 0.5).normalized()] * len(ring))
        self.gem(center + UP * radius * 0.16, (radius * 0.34, radius * 0.34, radius * 0.24), heart, turns=8)

    def build(self, name, path):
        points = [p for tri, _, _ in self.tris for p in tri]
        top = max(p.z for p in points) or 1.0
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([tuple(p) for p in points], [], [(i, i + 1, i + 2) for i in range(0, len(points), 3)])
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        flat = [c for _, colors, _ in self.tris for c in colors]
        for i, (point, color) in enumerate(zip(points, flat)):
            shade = self.foot + (1.1 - self.foot) * smooth(0.0, 0.75, point.z / top)
            shade *= 1.0 + 0.22 * noise.noise(point * 9.0)
            paint.data[i].color = (*(color * shade), 1.0)
        for polygon in mesh.polygons:
            polygon.use_smooth = True
        mesh.normals_split_custom_set_from_vertices([tuple(n) for _, _, normals in self.tris for n in normals])
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        mat.use_backface_culling = False
        tree_ = mat.node_tree
        shader = tree_.nodes["Principled BSDF"]
        shader.inputs["Roughness"].default_value = 0.92
        attribute = tree_.nodes.new("ShaderNodeVertexColor")
        attribute.layer_name = "Color"
        tree_.links.new(attribute.outputs["Color"], shader.inputs["Base Color"])
        mesh.materials.append(mat)
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(thing)
        bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", export_texcoords=False)
        print(f"{name}: {len(self.tris)} triangles")

    def stone(self, center, radii, seed, level=4, moss=0.6, wet=None, cuts=14):
        """A craggy rock: a ball shorn by random planes, roughened, veined and mossed."""
        rng = random.Random(seed)
        mesh = bmesh.new()
        bmesh.ops.create_icosphere(mesh, subdivisions=level, radius=1.0)
        planes = []
        for _ in range(cuts):
            way = Vector((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))).normalized()
            planes.append((way, rng.uniform(0.62, 0.92)))
        offset = Vector((seed * 1.7, seed * 0.9, seed * 2.3))
        for vert in mesh.verts:
            p = vert.co.normalized()
            for way, reach in planes:
                over = p.dot(way) - reach
                if over > 0:
                    p -= way * over
            swell = 1.0 + fbm(p + offset, 1.5) * 0.45 + fbm(p + offset, 5.0, 3) * 0.14
            swell -= (1.0 - smooth(0.0, 0.12, abs(noise.noise((p + offset) * 2.2)))) * 0.08
            vert.co = Vector((p.x * radii[0], p.y * radii[1], p.z * radii[2])) * swell + center
        bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
        mesh.normal_update()
        shade, stone, warm, pale = rgb("4a4a46"), rgb("87837a"), rgb("9c8c74"), rgb("c4bfae")
        leaf, lime = rgb("56682c"), rgb("9a9c5c")

        def color(vert, normal):
            p = vert.co
            local = p - center
            band = math.sin(local.z / radii[2] * 7.0 + fbm(p + offset, 4.0) * 5.0)
            c = mix(stone, warm, fbm(p + offset, 3.0) * 2.0 + 0.4)
            c = mix(c, shade, smooth(0.3, 0.9, band) * 0.45 + smooth(0.0, -0.25, fbm(p - offset, 7.0)))
            c = mix(c, pale, smooth(0.16, 0.30, fbm(p + offset * 2, 11.0)) * 0.8)
            green = smooth(0.45, 0.8, normal.z) * smooth(-0.12, 0.14, fbm(p + offset, 2.6)) * moss
            c = mix(c, mix(leaf, lime, fbm(p, 14.0) * 2 + 0.3), green)
            if wet is not None:
                c = mix(c, c * 0.35, smooth(wet + 0.10, wet - 0.02, p.z))
                barnacle = smooth(0.22, 0.34, noise.noise(p * 26.0)) * smooth(0.16, 0.0, abs(p.z - wet - 0.08))
                c = mix(c, pale, barnacle)
            return c

        for face in mesh.faces:
            corners = [v.co.copy() for v in face.verts]
            # Half smooth, half faceted, so edges stay crisp without looking cut from card.
            normals = [(v.normal + face.normal * 1.4).normalized() for v in face.verts]
            self.add(corners, [color(v, face.normal) for v in face.verts], normals)
        mesh.free()


def crown(clump, rng, pear, tones):
    """One scalloped silhouette, with folded sprays growing from its surface."""
    center = UP * (2.39 if pear else 2.19)
    clump.around = center
    mesh = bmesh.new()
    bmesh.ops.create_icosphere(mesh, subdivisions=4, radius=1)
    for vertex in mesh.verts:
        out = vertex.co.copy()
        angle = math.atan2(out.y, out.x)
        rise = out.z
        lobes = math.cos(5 * angle + rise * 2) * (1 - rise**2)
        swell = 1 + 0.105 * lobes + 0.19 * noise.noise(out * 2.1)
        # Pears taper to a high crown. Apples spread over the low scaffold branches.
        span = swell * (1 - rise * (0.32 if pear else 0.13))
        x = out.x * span * (0.73 if pear else 1.0)
        y = out.y * span * (0.67 if pear else 0.81)
        z = rise * (0.90 if pear else 0.73) * (0.94 + swell * 0.06)
        vertex.co = center + Vector((x + 0.08 * math.sin(4 * rise), y, z + 0.08 * lobes))
    mesh.normal_update()
    for face in mesh.faces:
        a, b, c = (vertex.co.copy() for vertex in face.verts)
        out = face.normal.copy()
        colors, normals = [], []
        for point in (a, b, c):
            normal = (point - center).normalized()
            light = max(0.0, min(4.0, 2.0 + normal.z * 1.8))
            low = min(3, int(light))
            colors.append(mix(Vector(tones[low].diffuse_color[:3]),
                              Vector(tones[low + 1].diffuse_color[:3]), light - low))
            normals.append(normal)
        clump.add([a, b, c], colors, normals)
        if out.z < -0.72:
            continue
        across = (b - a).normalized()
        for _ in range(1):
            at = a.lerp(b, rng.random()).lerp(c, rng.uniform(0.1, 0.72))
            length = rng.uniform(0.07, 0.12)
            along = (across * rng.uniform(-1, 1) + out * 0.55 - UP * 0.62).normalized()
            side = along.cross(out).normalized()
            tip = at + along * length
            # A curved oval silhouette avoids the old angular paper shards.
            rim = []
            for i in range(10):
                angle = TAU * i / 10
                t = (1 - math.cos(angle)) * 0.5
                point = at.lerp(tip, t) + side * math.sin(angle) * length * 0.22
                point += out * math.sin(math.pi * t) * length * 0.10
                rim.append(point)
            leaf_color = sum(colors, Vector()) / 3 * rng.uniform(0.98, 1.06)
            leaf_normal = ((at - center).normalized() + UP * 0.2).normalized()
            clump.add(rim, [leaf_color] * len(rim), [leaf_normal] * len(rim))
    mesh.free()
    clump.around = None


def trunk(clump, pear):
    """Carry the root flutes and grain up the same continuous rings of wood."""
    lean = -1 if pear else 1
    rings = []
    for z, x, y, radius, flare in [
        (-0.045, 0, 0, 0.19, 0.15), (0.055, 0, 0, 0.176, 0.105),
        (0.19, -0.012, 0.012, 0.153, 0.044), (0.39, -0.035, 0.02, 0.137, 0.012),
        (0.68, -0.022, 0.025, 0.126, 0), (0.96, 0.044, 0.014, 0.117, 0),
        (1.18, 0.073, 0, 0.104, 0), (1.42, 0.05, -0.02, 0.078, 0),
        (1.74, -0.03, 0, 0.056, 0), (2.08, 0, 0, 0.026, 0),
    ]:
        ring = []
        for i in range(24):
            a = TAU * i / 24 + 0.18 * math.sin(z * 3)
            out = Vector((math.cos(a), math.sin(a), 0))
            flute = (0.5 + 0.5 * math.cos(5 * a + 0.45 * math.sin(3 * a))) ** 2
            reach = radius * (1 + 0.043 * math.sin(i * 4.7)) + flare * flute
            point = Vector((x * lean, y, z)) + out * reach
            normal = (out + UP * (0.11 + flare * flute * 5)).normalized()
            ring.append((point, normal))
        rings.append(ring)
    wood = rgb("895538")
    for lower, upper in zip(rings, rings[1:]):
        for i in range(24):
            points, normals = zip(lower[i-1], lower[i], upper[i], upper[i-1])
            grain = 0.94 + 0.12 * math.sin(i * 2.6) + 0.07 * math.cos(i * 4.3)
            clump.add(points, [wood * grain] * 4, normals)


def tree(pear):
    def grow(clump, rng):
        bark = material("Orchard bark", "805035")
        trunk(clump, pear)
        tones = [material(f"Leaf {i} {pear}", c) for i, c in enumerate(
            ("344E38", "557343", "789346", "A3B650", "CED76B") if pear else
            ("25483F", "35664B", "548348", "80A54B", "B3C962"))]
        # Each scaffold starts inside the stem and forks beneath a crown lobe.
        for i, angle in enumerate((0.05, 3.06, 4.65, 1.64)):
            out = Vector((math.cos(angle), math.sin(angle), 0))
            side = UP.cross(out)
            base = Vector((-0.04 if pear else 0.04, 0, 0.91 + 0.105 * i))
            reach = 0.43 if pear else 0.56
            elbow = out * (reach * 0.62) + UP * (1.32 + i * 0.074)
            limb(clump, [base, base + out * 0.15 + UP * 0.18, elbow,
                         out * reach + UP * 1.68, out * (reach + 0.04) + UP * 1.96],
                 [0.084, 0.075, 0.061, 0.038, 0.016], bark, 10, rng, 0.045)
            limb(clump, [elbow, elbow + side * 0.17 + UP * 0.14,
                         elbow + side * 0.29 + UP * 0.42], [0.045, 0.029, 0.009], bark, 8)
        crown(clump, rng, pear, tones)

    return grow


def radial(angle):
    return Vector((math.cos(angle), math.sin(angle), 0))


def pine(clump, rng):
    bark = tuple(material("Pine wood", c) for c in ("8A5136", "713F29", "99603E"))
    limb(clump, [UP * -0.03, UP * 0.22, UP * 1.4, UP * 2.9, UP * 4.01],
         [0.21, 0.132, 0.097, 0.045, 0.005], bark, 15, rng, 0.14)
    dark, light = rgb("1B463D"), rgb("8BB479")
    for i in range(63):
        t = i / 62
        out = radial(i * 2.4 + rng.uniform(-0.19, 0.19))
        side = UP.cross(out)
        span = (1.19 - 1.12 * t) * rng.uniform(0.86, 1.09)
        root = UP * (1.14 + t * 2.82)
        dip = rng.uniform(0.29, 0.47) * span

        def bough(u):
            return root + out * span * u + UP * (0.15*u*u - dip * (2.5*u - 1.8*u*u))

        limb(clump, [bough(k / 4) for k in range(5)],
             [0.026 * (1 - t), 0.018, 0.012, 0.008, 0.002], bark, 5)
        # Feather each curved branch with overlapping, pendant fans of needles.
        tint = rng.uniform(0.05, 0.23) + t * 0.28
        for j in range(9):
            u = (j + 0.4) / 9
            start = bough(u)
            size = (0.105 + span * 0.29) * (1 - 0.48 * u)
            for k in (-1, 0, 1):
                across = k * (1.04 - 0.74*u)
                lift = 1.24*u*u - 0.51 - abs(k)*0.54 + t*0.55
                axis = out * 0.74 + side * across + UP * lift
                normal = (UP + side * k * 0.65 + out * 0.4).normalized()
                cross = normal.cross(axis).normalized()
                color = mix(dark, light, tint + u * 0.37 + rng.uniform(-0.09, 0.09))
                for ray in range(-3, 4):
                    delta = ray / 3
                    end = start + (axis + cross * delta * 0.44) * size * (1 - abs(delta)*0.27)
                    bend = start.lerp(end, 0.52) + UP * size * 0.15
                    w = cross * size * 0.105
                    clump.add([start, bend - w, end, bend + w],
                              [color * 0.52, color, color * 1.36, color], [normal] * 4)


def reeds(clump, rng):
    greens = [material(f"Reed {i}", c) for i, c in enumerate(("4A5C28", "66782F", "8C9440"))]
    husk, fluff = material("Cattail", "5A3620"), material("Cattail tip", "C2A870")
    for _ in range(46):
        base = Vector((rng.gauss(0, 0.07), rng.gauss(0, 0.09), 0))
        lean = Vector((rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 0))
        clump.blade(base, base + lean + UP * rng.uniform(0.3, 0.72), 0.018, rng.choice(greens), 0.08)
    for _ in range(5):
        base = Vector((rng.gauss(0, 0.06), rng.gauss(0, 0.07), 0))
        top = base + Vector((rng.uniform(-0.07, 0.07), rng.uniform(-0.07, 0.07), rng.uniform(0.5, 0.78)))
        clump.stem(base, top, 0.007, greens[1])
        clump.gem(top, (0.022, 0.022, 0.13), husk, turns=8)
        clump.stem(top + UP * 0.06, top + UP * 0.13, 0.004, fluff)


def lilies(clump, rng):
    pads = [material(f"Lily {i}", c) for i, c in enumerate(("3F6134", "547A38", "6E8C42"))]
    petal, heart = material("Lily petal", "E9D9D2"), material("Lily heart", "D9A441")
    for index in range(11):
        center = Vector((rng.uniform(-0.45, 0.45), rng.uniform(-0.55, 0.55), 0.008 + index * 0.0006))
        radius, turn = rng.uniform(0.07, 0.15), rng.uniform(0, TAU)
        rim = [center + Vector((math.cos(turn + 0.3 + i * (TAU - 0.6) / 10) * radius,
                                math.sin(turn + 0.3 + i * (TAU - 0.6) / 10) * radius, 0.004))
               for i in range(11)]
        tone = rng.choice(pads)
        for a, b in zip(rim, rim[1:]):
            clump.face([center, a, b], tone)
        if index % 4 == 1:
            clump.head(center + UP * 0.02, 0.055, 7, petal, heart, 0.8)


def driftwood(clump, rng):
    wood, weed = material("Drift wood", "8C7558"), material("Drift weed", "4F6134")
    limb(clump, [Vector((-0.42, -0.05, 0.0)), Vector((0, 0.02, 0.035)), Vector((0.4, -0.02, 0.01))],
         [0.055, 0.075, 0.045], wood, 9, rng, 0.2, cap=wood)
    limb(clump, [Vector((0.05, 0.02, 0.05)), Vector((0.2, 0.2, 0.13))], [0.035, 0.012], wood, 6)
    for _ in range(26):
        at = Vector((rng.uniform(-0.5, 0.5), rng.uniform(-0.28, 0.28), 0.0))
        turn = rng.uniform(0, TAU)
        clump.blade(at, at + Vector((math.cos(turn) * 0.16, math.sin(turn) * 0.16, 0.004)), 0.022, weed)


def rocks(layout, moss, level=3, wet=None):
    def grow(clump, rng):
        for index, (x, y, z, rx, ry, rz) in enumerate(layout):
            clump.stone(Vector((x, y, z)), (rx, ry, rz), rng.randrange(1000), level if index == 0 else level - 1,
                        moss, wet)

    return grow


def main():
    stones = {
        "flora/boulder": rocks([(0, 0, 0.14, 0.31, 0.27, 0.23), (0.29, 0.1, 0.07, 0.17, 0.15, 0.13),
                                (-0.25, -0.15, 0.045, 0.13, 0.11, 0.09)], 0.9, 4),
        "flora/flat-rock": rocks([(0, 0, 0.05, 0.33, 0.26, 0.11), (0.07, 0.02, 0.14, 0.2, 0.17, 0.08)], 0.85, 4),
        "flora/pebbles": rocks([(0, 0, 0.03, 0.10, 0.08, 0.055), (0.15, 0.05, 0.02, 0.065, 0.06, 0.04),
                                (-0.12, 0.09, 0.017, 0.055, 0.06, 0.035), (0.03, -0.12, 0.013, 0.045, 0.04, 0.028)],
                               0.3, 2),
        # Sea stacks stand in the water, whose surface meets them at z = 0.
        "world/sea-rock-a": rocks([(0, 0, 0.20, 0.40, 0.38, 0.62), (0.34, 0.14, 0.02, 0.28, 0.26, 0.30),
                                   (-0.26, -0.24, -0.02, 0.22, 0.24, 0.22), (-0.34, 0.22, -0.05, 0.16, 0.15, 0.17)],
                                  0.55, 4, 0.0),
        "world/sea-rock-b": rocks([(0, 0, 0.06, 0.52, 0.42, 0.30), (-0.16, 0.08, 0.28, 0.24, 0.22, 0.25),
                                   (0.44, -0.18, -0.04, 0.22, 0.20, 0.17)], 0.45, 4, 0.0),
    }
    plants = {
        "apple-tree": tree(False),
        "pear-tree": tree(True),
        "world/stump": world["stump"],
        "world/log": world["log"],
        "world/weeds": world["weeds"],
        "world/reeds": reeds,
        "world/lilies": lilies,
        "world/driftwood": driftwood,
    }
    plants.update({f"flora/{name}": grow for name, grow in flora["FLORA"].items()})
    plants["pine-tree"] = pine
    selected = set(sys.argv[sys.argv.index("--") + 1:]) if "--" in sys.argv else set()
    for seed, (name, grow) in enumerate({**stones, **plants}.items()):
        if selected and name not in selected:
            continue
        bpy.ops.wm.read_factory_settings(use_empty=True)
        rock = name in stones
        # Leaves already darken toward their insides; stones carry their own shade.
        foot = 0.72 if rock or name.endswith("tree") else 0.5
        clump = Soft(seed + 7, foot)
        grow(clump, random.Random(seed + 41))
        path = assets / f"{name}.glb"
        path.parent.mkdir(parents=True, exist_ok=True)
        clump.build(name.split("/")[-1], path)


main()
