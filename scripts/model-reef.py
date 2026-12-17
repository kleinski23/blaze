"""Build the reef under Lantern Shoal: one mesh to a file, coloured by vertex.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-reef.py

The game loads each file's first primitive and lays its own water material on it, so only
shapes and vertex colours matter here. Creatures face -Y, which the game sees as +Z.
"""
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector, noise
from mathutils.bvhtree import BVHTree

root = Path(__file__).resolve().parents[1]
out = root / "assets/farm/reef"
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


def fbm(point, scale=1.0, octaves=4):
    total, height = 0.0, 0.5
    p = point * scale
    for _ in range(octaves):
        total += noise.noise(p) * height
        p = p * 2.03 + Vector((3.1, 1.7, 9.2))
        height *= 0.5
    return total


def cells(point, scale):
    """Distance to the nearest and second nearest of scattered points."""
    distances = noise.voronoi(point * scale)[0]
    return distances[0], distances[1]


class Model:
    def __init__(self):
        self.points, self.colors, self.faces = [], [], []

    def vert(self, point, color):
        self.points.append(tuple(point))
        self.colors.append((*color, 1.0))
        return len(self.points) - 1

    def grid(self, rows, cols, at, wrap=False):
        """A sheet of points; `at(u, v)` gives each one's place and colour."""
        first = len(self.points)
        width = cols if wrap else cols + 1
        for row in range(rows + 1):
            for col in range(width):
                self.vert(*at(row / rows, col / cols))
        for row in range(rows):
            for col in range(cols):
                a = first + row * width + col
                b = first + row * width + (col + 1) % width
                self.faces.append((a, b, b + width, a + width))

    def tube(self, path, radius, color, sides=9, bumps=0.0, cap=True):
        """A round sweep along `path`; `radius(t)` and `color(t, angle, point)`."""
        frames = []
        side = None
        for i, point in enumerate(path):
            ahead = path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]
            ahead.normalize()
            side = ahead.orthogonal() if side is None else side - ahead * side.dot(ahead)
            side.normalize()
            frames.append((point, side.copy(), ahead.cross(side)))

        def at(u, v):
            i = min(int(round(u * (len(path) - 1))), len(path) - 1)
            point, a, b = frames[i]
            angle = v * TAU
            normal = a * math.cos(angle) + b * math.sin(angle)
            r = radius(u)
            place = point + normal * r
            place += normal * r * bumps * fbm(place, 17.0, 2)
            return place, color(u, v, place)

        self.grid(len(path) - 1, sides, at, wrap=True)
        if cap:
            end = path[-1] + (path[-1] - path[-2]).normalized() * radius(1.0) * 0.8
            tip = self.vert(end, color(1.0, 0.0, end))
            base = len(self.points) - 1 - sides
            for i in range(sides):
                self.faces.append((base + i, base + (i + 1) % sides, tip))

    def ball(self, center, size, color, detail=3, lump=None):
        """A squashed, lumpy icosphere; `color(direction, point)`."""
        mesh = bmesh.new()
        bmesh.ops.create_icosphere(mesh, subdivisions=detail, radius=1.0)
        first = len(self.points)
        mesh.verts.ensure_lookup_table()
        for vert in mesh.verts:
            d = vert.co.normalized()
            swell = 1.0 + (lump(d) if lump else 0.0)
            point = Vector((d.x * size[0], d.y * size[1], d.z * size[2])) * swell + center
            self.vert(point, color(d, point))
        for face in mesh.faces:
            self.faces.append(tuple(first + v.index for v in face.verts))
        mesh.free()

    def settle(self, normals, keep):
        """Mute the palette and bake in the shade that crevices keep from the light."""
        tree = BVHTree.FromPolygons(self.points, self.faces)
        xs, ys, zs = zip(*self.points)
        reach = 0.22 * max(max(xs) - min(xs), max(ys) - min(ys), max(zs) - min(zs))
        rays = 24
        spread = []
        for i in range(rays):
            z = 1 - 2 * (i + 0.5) / rays
            r = math.sqrt(1 - z * z)
            spread.append(Vector((math.cos(i * 2.39996) * r, math.sin(i * 2.39996) * r, z)))
        for i, (point, normal) in enumerate(zip(self.points, normals)):
            start = Vector(point) + normal * reach * 0.02
            hidden = 0.0
            for way in spread:
                if way.dot(normal) < 0:
                    way = -way
                hit = tree.ray_cast(start, way, reach)
                if hit[0] is not None:
                    hidden += 1.0 - 0.6 * hit[3] / reach
            open_ = 1.0 - 0.72 * hidden / rays
            color = Vector(self.colors[i][:3])
            gray = color.dot(Vector((0.21, 0.72, 0.07)))
            color = Vector((gray,) * 3).lerp(color, keep) * 0.9 * open_
            self.colors[i] = (*color, 1.0)

    def save(self, name, keep=0.66):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], self.faces)
        work = bmesh.new()
        work.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(work, faces=work.faces)
        work.to_mesh(mesh)
        work.free()
        mesh.update()
        self.settle([v.normal.copy() for v in mesh.vertices], keep)
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        for i, color in enumerate(self.colors):
            paint.data[i].color = color
        for polygon in mesh.polygons:
            polygon.use_smooth = True
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        material.use_backface_culling = False
        mesh.materials.append(material)
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(thing)
        bpy.ops.object.select_all(action="DESELECT")
        thing.select_set(True)
        bpy.context.view_layer.objects.active = thing
        bpy.ops.export_scene.gltf(
            filepath=str(out / f"{name}.glb"), export_format="GLB", use_selection=True,
            export_vertex_color="ACTIVE", export_all_vertex_colors=True,
            export_materials="EXPORT", export_texcoords=False, export_animations=False,
        )
        print(f"{name}: {len(mesh.polygons)} faces", file=sys.stderr)


def curve(start, bend, end, steps):
    """A quadratic sweep from `start` to `end` pulled toward `bend`."""
    return [
        start.lerp(bend, t).lerp(bend.lerp(end, t), t)
        for t in (i / steps for i in range(steps + 1))
    ]


def rock(name, seed, squash):
    model = Model()
    offset = Vector((seed * 7.3, seed * 2.9, seed))
    stone, shade, warm = rgb("6d7f86"), rgb("2b3a48"), rgb("8a7f74")
    algae, pink, pale = rgb("3f7a4a"), rgb("b56a8a"), rgb("c9d2c4")

    def lump(d):
        ridge = 1.0 - abs(noise.noise(d * 2.3 + offset)) * 1.6
        return fbm(d + offset, 1.4) * 0.55 + ridge * 0.17 - 0.12 + fbm(d + offset, 6.0, 3) * 0.14

    def color(d, p):
        cavity = smooth(-0.15, 0.25, lump(d))
        c = mix(shade, mix(stone, warm, smooth(-0.1, 0.3, fbm(p + offset, 1.6))), 0.25 + cavity * 0.8)
        c = mix(c, algae, smooth(0.25, 0.8, d.z) * smooth(-0.05, 0.25, fbm(p + offset, 3.2)))
        c = mix(c, pink, smooth(0.20, 0.30, fbm(p - offset, 2.4)))
        near, _ = cells(p + offset, 9.0)
        return mix(c, pale, smooth(0.16, 0.08, near) * 0.7)

    model.ball(Vector((0, 0, squash * 0.55)), (0.55, 0.47, squash), color, 5, lump)
    model.save(name)


def branch_coral(name, seed, low, high, tip):
    random.seed(seed)
    model = Model()
    base, mid, end = rgb(low), rgb(high), rgb(tip)

    def grow(start, way, length, thick, depth):
        bend = start + way * length * 0.55 + Vector((random.uniform(-1, 1), random.uniform(-1, 1), 0.6)) * length * 0.18
        stop = start + (way + UP * 0.45).normalized() * length
        path = curve(start, bend, stop, 6)
        level = depth / 4.0

        def color(t, _, p):
            h = level + t * 0.25
            c = mix(base, mid, h * 1.6)
            c = mix(c, end, smooth(0.6, 1.05, h))
            near, _ = cells(p, 34.0)
            return mix(c, end, smooth(0.22, 0.10, near) * 0.55)

        model.tube(path, lambda t: thick * (1.0 - t * 0.32), color, sides=8, bumps=0.55, cap=depth >= 3)
        if depth < 3:
            for side in (-1, 1) if depth else (-1, 0, 1):
                turn = Vector((random.uniform(-1, 1), random.uniform(-0.6, 0.6), random.uniform(0.2, 0.9)))
                turn.x += side * 0.8
                grow(stop, turn.normalized(), length * random.uniform(0.68, 0.85), thick * 0.68, depth + 1)

    model.ball(Vector((0, 0, 0.03)), (0.16, 0.14, 0.07), lambda d, p: base * 0.7, 3)
    grow(Vector((0, 0, 0.02)), UP, 0.27, 0.070, 0)
    model.save(name)


def brain_coral(name):
    model = Model()
    ridge, groove, glow = rgb("a9a45a"), rgb("2c2318"), rgb("d8e8a8")

    def winding(d):
        warped = d + Vector((fbm(d, 2.0), fbm(d + Vector((5, 2, 1)), 2.0), 0)) * 0.7
        return abs(noise.noise(warped * 3.4))

    def lump(d):
        return smooth(0.02, 0.22, winding(d)) * 0.19 - 0.11

    def color(d, p):
        w = winding(d)
        c = mix(groove, ridge, smooth(0.05, 0.22, w))
        return mix(c, glow, smooth(0.28, 0.5, w)) * (0.65 + 0.35 * max(0.0, d.z))

    model.ball(Vector((0, 0, 0.19)), (0.36, 0.34, 0.27), color, 5, lump)
    model.save(name)


def fan_coral(name):
    random.seed(11)
    model = Model()
    stem, lace = rgb("3a2030"), rgb("94687c")

    def grow(start, angle, length, thick, depth):
        way = Vector((math.sin(angle), random.uniform(-0.04, 0.04), math.cos(angle)))
        stop = start + way * length
        path = curve(start, start.lerp(stop, 0.5) + Vector((random.uniform(-0.03, 0.03), 0, 0.02)), stop, 4)
        model.tube(path, lambda t: thick * (1 - t * 0.3), lambda t, a, p: mix(stem, lace, (depth + t) / 5.0),
                   sides=6, cap=depth >= 4)
        if depth < 4:
            # Cross twigs make the net.
            for k in (0.35, 0.7):
                at = start.lerp(stop, k)
                for side in (-1, 1):
                    twig = at + Vector((math.sin(angle + side * 1.25), 0, math.cos(angle + side * 1.25))) * length * 0.42
                    model.tube(curve(at, at.lerp(twig, 0.5) + UP * 0.02, twig, 3), lambda t: thick * 0.34,
                               lambda t, a, p: lace, sides=5)
            for side in (-1, 1):
                grow(stop, angle + side * random.uniform(0.28, 0.55), length * 0.80, thick * 0.66, depth + 1)

    for angle in (-0.55, 0.0, 0.55):
        grow(Vector((0, 0, 0.02)), angle, 0.27, 0.034, 0)
    model.save(name)


def sponge(name):
    random.seed(5)
    model = Model()
    deep, body, lip = rgb("2e2438"), rgb("6e5c78"), rgb("b4a4b8")
    for x, y, height, wide in ((0, 0, 0.66, 0.11), (-0.19, 0.05, 0.46, 0.09), (0.18, -0.03, 0.36, 0.085),
                               (0.05, 0.17, 0.28, 0.07), (-0.09, -0.16, 0.22, 0.065)):
        lean = Vector((x * 0.5, y * 0.5, 0))
        path = curve(Vector((x, y, 0)), Vector((x, y, height * 0.5)), Vector((x, y, height)) + lean, 12)

        def color(t, v, p):
            near, _ = cells(p, 24.0)
            c = mix(deep, body, t * 1.3 + fbm(p, 7.0) * 0.5)
            c = mix(c, deep, smooth(0.34, 0.16, near) * 0.8)
            return mix(c, lip, smooth(0.86, 1.0, t))

        def radius(t):
            return wide * (0.72 + 0.28 * math.sin(t * 2.6) + 0.22 * smooth(0.8, 1.0, t))

        model.tube(path, radius, color, sides=16, bumps=0.30, cap=False)
        # The mouth: a lip rolled inward down a dark throat.
        top = path[-1]
        throat = [top, top + UP * 0.012, top - UP * 0.02, top - UP * height * 0.45]
        sizes = [radius(1.0), radius(1.0) * 0.82, radius(1.0) * 0.62, radius(1.0) * 0.30]
        model.tube(throat, lambda t: sizes[round(t * 3)], lambda t, v, p: mix(lip, deep * 0.35, t * 1.8), sides=16, cap=False)
    model.save(name)


def table_coral(name):
    random.seed(9)
    model = Model()
    under, top, rim = rgb("1f5560"), rgb("3fb3a2"), rgb("c8fff0")
    model.tube(curve(Vector((0, 0, 0)), Vector((0.04, 0, 0.12)), Vector((0, 0, 0.22)), 5),
               lambda t: 0.09 - t * 0.02, lambda t, v, p: under, bumps=0.5, cap=False)
    for center, wide, lift in ((Vector((0, 0, 0.24)), 0.46, 0.0), (Vector((0.24, 0.12, 0.38)), 0.26, 0.2)):
        def at(u, v):
            angle = v * TAU
            frill = 1.0 + 0.16 * fbm(Vector((math.cos(angle), math.sin(angle), lift)), 3.0)
            r = wide * u * frill
            p = center + Vector((math.cos(angle) * r, math.sin(angle) * r, u * u * wide * 0.16))
            near, _ = cells(p, 22.0)
            p.z += smooth(0.3, 0.0, near) * 0.028 * (u > 0.1)
            c = mix(under, top, u * 1.4)
            c = mix(c, rim, max(smooth(0.82, 1.0, u), smooth(0.20, 0.06, near) * 0.8))
            return p, c

        model.grid(16, 48, at, wrap=True)
        model.tube([center - UP * 0.08, center - UP * 0.04, center], lambda t: 0.05 + t * wide * 0.4,
                   lambda t, v, p: under, sides=20, cap=False)
    model.save(name)


def anemone(name):
    random.seed(21)
    model = Model()
    foot, stalk, tip = rgb("3e2a20"), rgb("a8826c"), rgb("e8dcc0")
    model.tube(curve(Vector((0, 0, 0)), Vector((0, 0, 0.05)), Vector((0, 0, 0.11)), 5),
               lambda t: 0.17 - t * 0.03,
               lambda t, v, p: mix(foot, stalk * 0.7, t) * (0.85 + 0.3 * (int(v * 16) % 2)), sides=24, cap=False)
    model.ball(Vector((0, 0, 0.11)), (0.14, 0.14, 0.035), lambda d, p: mix(stalk, foot, d.z), 3)
    for i in range(64):
        ring = 0.035 + 0.115 * math.sqrt(i / 64)
        angle = i * 2.39996
        start = Vector((math.cos(angle) * ring, math.sin(angle) * ring, 0.11))
        out_ = Vector((math.cos(angle), math.sin(angle), 0))
        length = 0.16 + ring * 0.9 + random.uniform(-0.03, 0.04)
        stop = start + out_ * length * 0.62 + UP * length * random.uniform(0.55, 0.95)
        model.tube(curve(start, start + out_ * 0.02 + UP * length * 0.8, stop, 7),
                   lambda t: 0.014 * (1 - t * 0.45) + 0.008 * smooth(0.82, 1.0, t),
                   lambda t, v, p: mix(mix(foot, stalk, t * 2), tip, smooth(0.62, 0.95, t)), sides=6)
    model.save(name)


def blade(model, base, way, length, wide, dark, light, twist, seed):
    """A ruffled leaf with a pale midrib."""
    side = way.cross(UP).normalized()
    lift = side.cross(way).normalized()

    def at(u, v):
        across = v * 2 - 1
        spread = math.sin(math.pi * min(0.98, u * 0.9 + 0.06)) * wide
        ruffle = math.sin(u * 17 + seed) * abs(across) ** 2 * wide * 0.45
        roll = twist * u
        s = side * math.cos(roll) + lift * math.sin(roll)
        n = lift * math.cos(roll) - side * math.sin(roll)
        p = base + way * length * u + s * spread * across + n * ruffle
        p.z -= u * u * length * 0.28
        c = mix(dark, light, u * 0.7 + abs(across) * 0.45 + fbm(p, 9.0) * 0.5)
        return p, mix(c, light * 1.5, smooth(0.16, 0.0, abs(across)) * 0.7)

    model.grid(14, 8, at)


def kelp(name, seed, dark, light):
    """One length of kelp, a segment 0.32 tall that the game stacks."""
    random.seed(seed)
    model = Model()
    low, high = rgb(dark), rgb(light)
    model.tube(curve(Vector((0, 0, -0.02)), Vector((random.uniform(-0.02, 0.02), 0, 0.16)), Vector((0, 0, 0.34)), 8),
               lambda t: 0.022, lambda t, v, p: mix(low, high, 0.35), sides=8, cap=False)
    for i, side in enumerate((-1, 1, -1)):
        start = Vector((0, 0, 0.05 + i * 0.11))
        way = Vector((side * 0.85, random.uniform(-0.55, 0.55), random.uniform(0.35, 0.8))).normalized()
        model.ball(start + way * 0.035, (0.028, 0.028, 0.040), lambda d, p: mix(low, rgb("c9b84a"), 0.4 + d.z * 0.5), 2)
        blade(model, start + way * 0.04, way, random.uniform(0.28, 0.40), random.uniform(0.050, 0.072),
              low, high, random.uniform(-1.4, 1.4), i * 2 + seed)
    model.save(name)


def seagrass(name):
    random.seed(31)
    model = Model()
    low, high = rgb("14503f"), rgb("9ad66a")
    for _ in range(34):
        base = Vector((random.gauss(0, 0.09), random.gauss(0, 0.09), 0))
        height = random.uniform(0.22, 0.55)
        lean = Vector((random.uniform(-0.2, 0.2), random.uniform(-0.2, 0.2), 0))
        path = curve(base, base + UP * height * 0.7, base + lean + UP * height, 8)
        side = lean.cross(UP).normalized() if lean.length > 0.01 else Vector((1, 0, 0))
        wide = random.uniform(0.010, 0.018)

        def at(u, v):
            p = path[round(u * 8)] + side * (v - 0.5) * 2 * wide * (1 - u ** 3)
            return p, mix(low, high, u + (0.2 if v == 0.5 else 0.0) - 0.1)

        model.grid(8, 2, at)
    model.save(name)


def starfish(name):
    model = Model()
    deep, body, dot = rgb("a5301f"), rgb("f2783a"), rgb("ffe3b0")

    def at(u, v):
        angle = v * TAU
        arm = (0.5 + 0.5 * math.cos(angle * 5)) ** 2.2
        reach = 0.075 + 0.20 * arm
        r = u * reach
        height = 0.062 * (1 - u ** 1.6) + 0.006
        p = Vector((math.cos(angle) * r, math.sin(angle) * r, height))
        near, _ = cells(p, 38.0)
        knob = smooth(0.30, 0.05, near)
        p.z += knob * 0.014 * (1 - u * 0.5)
        ridge = smooth(0.93, 1.0, abs(math.cos(angle * 2.5))) * smooth(0.1, 0.5, u)
        c = mix(deep, body, 1 - u * 0.6 + fbm(p, 12.0))
        return p, mix(c, dot, max(knob * 0.85, ridge * 0.55))

    model.grid(18, 100, at, wrap=True)
    model.save(name)


def urchin(name):
    random.seed(41)
    model = Model()
    core, spine, tip = rgb("1b1030"), rgb("3b2470"), rgb("b48cff")
    model.ball(Vector((0, 0, 0.09)), (0.10, 0.10, 0.075), lambda d, p: mix(core, spine, fbm(p, 20.0) + 0.3), 4)
    for i in range(120):
        z = 1 - (i + 0.5) / 120 * 1.35
        r = math.sqrt(max(0.0, 1 - z * z))
        d = Vector((math.cos(i * 2.39996) * r, math.sin(i * 2.39996) * r, z))
        start = Vector((0, 0, 0.09)) + Vector((d.x * 0.09, d.y * 0.09, d.z * 0.065))
        stop = start + d * random.uniform(0.09, 0.17)
        model.tube([start, start.lerp(stop, 0.5), stop], lambda t: 0.0065 * (1 - t) + 0.0008,
                   lambda t, v, p: mix(spine, tip, t ** 2), sides=4)
    model.save(name)


def interp(keys, u):
    for (a, va), (b, vb) in zip(keys, keys[1:]):
        if u <= b:
            t = smooth(0, 1, (u - a) / (b - a))
            return va + (vb - va) * t
    return keys[-1][1]


def fin(model, root_a, root_b, tip_a, tip_b, color, edge, rays=7):
    """A thin membrane strung between a root line and a tip line."""
    def at(u, v):
        root_point = root_a.lerp(root_b, v)
        tip = tip_a.lerp(tip_b, v)
        p = root_point.lerp(tip, u)
        p += (tip - root_point) * 0.10 * u * math.sin(v * rays * math.pi) ** 2
        stripe = smooth(0.75, 1.0, abs(math.sin(v * rays * math.pi)))
        return p, mix(mix(color, edge, smooth(0.6, 1.0, u)), color * 0.45, stripe * 0.6)

    model.grid(6, rays * 4, at)


def fish(name, height, width, paint, fin_color, fin_edge, dorsal=1.0, long_fins=False, extra=None):
    """A fish 0.44 long nose to tail root, and its tail in a second file.

    With `extra`, one whole fish in one file instead: it adds what the shape lacks.
    """
    model = Model()
    deep = [(0, 0.06), (0.10, 0.50), (0.30, 0.95), (0.45, 1.0), (0.65, 0.78), (0.85, 0.36), (1.0, 0.17)]
    thick = [(0, 0.08), (0.12, 0.66), (0.32, 1.0), (0.55, 0.82), (0.80, 0.40), (1.0, 0.14)]

    def at(u, v):
        angle = v * TAU
        y = -0.22 + u * 0.44
        rz = interp(deep, u) * height
        rx = interp(thick, u) * width
        x, z = math.cos(angle) * rx, math.sin(angle) * rz
        p = Vector((x, y, z))
        belly = smooth(0.0, -1.0, math.sin(angle))
        back = smooth(0.2, 1.0, math.sin(angle))
        c = paint(u, math.sin(angle), p)
        c = mix(c, c * 1.6 + Vector((0.1, 0.1, 0.1)), belly * 0.6)
        c = mix(c, c * 0.45, back * 0.6)
        # Rows of scales.
        scale = (math.sin(y * 210 + (int((v * 40)) % 2) * math.pi) * math.sin(angle * 20))
        c = c * (1.0 + 0.16 * scale * smooth(0.22, 0.36, u) * smooth(0.95, 0.8, u))
        # Gill line and mouth.
        c = mix(c, c * 0.4, smooth(0.014, 0.0, abs(u - 0.27 - 0.03 * math.cos(angle * 2))) * 0.8)
        c = mix(c, rgb("40201c"), smooth(0.06, 0.0, u) * smooth(0.35, 0.0, abs(math.sin(angle) + 0.15)))
        return p, c

    model.grid(44, 40, at, wrap=True)
    nose = model.vert(Vector((0, -0.228, 0)), paint(0, 0, Vector((0, -0.22, 0))) * 0.6)
    for i in range(40):
        model.faces.append((i, (i + 1) % 40, nose))
    u = 0.15
    eye_x = interp(thick, u) * width * 0.90
    for side in (-1, 1):
        at_eye = Vector((side * eye_x, -0.22 + u * 0.44, height * 0.22))
        size = min(height * 0.26, 0.026)

        def iris(d, p, side=side):
            facing = d.x * side - d.y * 0.25
            c = mix(rgb("f4f1e4"), rgb("f2b632"), smooth(0.55, 0.70, facing))
            c = mix(c, rgb("05070c"), smooth(0.78, 0.86, facing))
            return mix(c, rgb("ffffff"), smooth(0.975, 0.99, d.x * side * 0.85 - d.y * 0.3 + d.z * 0.43))

        model.ball(at_eye, (size * 0.75, size, size), iris, 4)

    def top(u):
        return Vector((0, -0.22 + u * 0.44, interp(deep, u) * height * 0.9))

    def bottom(u):
        return Vector((0, -0.22 + u * 0.44, -interp(deep, u) * height * 0.9))

    lift = height * (1.5 if long_fins else 0.85) * dorsal
    sweep = 0.20 if long_fins else 0.07
    fin(model, top(0.30), top(0.80), top(0.30) + Vector((0, 0.05, lift * 0.8)),
        top(0.80) + Vector((0, sweep, lift)), fin_color, fin_edge, 9)
    fin(model, bottom(0.55), bottom(0.82), bottom(0.55) + Vector((0, 0.03, -lift * 0.55)),
        bottom(0.82) + Vector((0, sweep, -lift * 0.75)), fin_color, fin_edge, 6)
    for side in (-1, 1):
        start = Vector((side * interp(thick, 0.32) * width * 0.95, -0.075, -height * 0.18))
        fin(model, start, start + Vector((0, 0.02, -height * 0.25)),
            start + Vector((side * 0.075, 0.07, height * 0.05)),
            start + Vector((side * 0.055, 0.085, -height * 0.55)), fin_color, fin_edge, 5)
    if extra is None:
        model.save(name, 0.8)

    tail = Model()
    fork = 0.55 if long_fins else 1.0
    fin(tail, Vector((0, -0.01, height * 0.16)), Vector((0, -0.01, -height * 0.16)),
        Vector((0, 0.15, height * 0.95)), Vector((0, 0.15, -height * 0.95)), fin_color, fin_edge, 9)
    # Pull the middle of the trailing edge in to fork it.
    for i, (x, y, z) in enumerate(tail.points):
        along = smooth(0.0, 0.15, y)
        tail.points[i] = (x, y - along * (1 - min(1.0, abs(z) / (height * 0.9))) * 0.06 * fork, z)
    if extra is None:
        tail.save(f"{name}-tail", 0.8)
        return
    base = len(model.points)
    model.points += [Vector(p) + Vector((0, 0.22, 0)) for p in tail.points]
    model.colors += tail.colors
    model.faces += [tuple(i + base for i in face) for face in tail.faces]
    extra(model)
    model.save(name, 0.8)


def fishes():
    orange, white, ink = rgb("f4711f"), rgb("f7f4ea"), rgb("14101a")

    def clown(u, up, p):
        c = orange
        for center, wide in ((0.30, 0.065), (0.62, 0.07), (0.93, 0.05)):
            gap = abs(u - center - 0.035 * up * up)
            c = mix(c, ink, smooth(wide + 0.02, wide, gap))
            c = mix(c, white, smooth(wide, wide - 0.015, gap))
        return c

    fish("fish-clown", 0.110, 0.066, clown, orange, ink)

    blue, navy, gold = rgb("2e5478"), rgb("101a34"), rgb("bca256")

    def tang(u, up, p):
        c = mix(blue, rgb("4c7c94"), fbm(p, 14.0) + 0.2)
        mark = smooth(0.14, 0.05, abs(up - 0.25 - 0.35 * math.sin(u * 4.0))) * smooth(0.18, 0.3, u)
        c = mix(c, navy, max(mark, smooth(0.55, 0.62, u) * smooth(0.45, 0.2, abs(up + 0.1))))
        return mix(c, gold, smooth(0.84, 0.92, u))

    fish("fish-tang", 0.145, 0.052, tang, rgb("1c2c4c"), gold, dorsal=0.7)

    silver, teal = rgb("bfe8ee"), rgb("2f9fb8")

    def damsel(u, up, p):
        c = mix(silver, teal, smooth(-0.3, 0.8, up))
        near, _ = cells(p, 30.0)
        c = mix(c, rgb("ffffff"), smooth(0.2, 0.05, near) * 0.5)
        return mix(c, gold, smooth(0.72, 0.95, u))

    fish("fish-damsel", 0.082, 0.042, damsel, teal, gold)

    purple, amber = rgb("3e3652"), rgb("b09462")

    def angel(u, up, p):
        band = math.sin((u * 6.5 + up * up * 1.4) * math.pi)
        c = mix(purple, amber, smooth(0.25, 0.6, band))
        c = mix(c, ink, smooth(0.14, 0.02, abs(band - 0.1)))
        return mix(c, amber, smooth(0.14, 0.05, u))

    fish("fish-angel", 0.185, 0.050, angel, purple, amber, dorsal=1.0, long_fins=True)


def turtle():
    model = Model()
    dark, shell, amber, skin, cream = rgb("1f2f1c"), rgb("5d6f2e"), rgb("b98a35"), rgb("7da35c"), rgb("e8ddae")

    def plates(d, p):
        near, second = cells(Vector((p.x * 1.0, p.y * 0.8, 0)), 4.6)
        seam = smooth(0.09, 0.02, second - near)
        c = mix(shell, amber, smooth(0.45, 0.05, near) + fbm(p, 16.0) * 0.7)
        c = mix(c, dark, seam)
        rim = smooth(0.35, 0.05, d.z)
        c = mix(c, mix(amber, dark, smooth(0.4, 0.6, math.sin(math.atan2(p.y, p.x) * 22) * 0.5 + 0.5)), rim)
        return mix(c, cream, smooth(0.02, -0.25, d.z))

    def dome(d):
        near, second = cells(Vector((d.x * 0.42, d.y * 0.4, 0)), 4.6)
        return smooth(0.0, 0.16, second - near) * 0.05 * max(0.0, d.z) - 0.03 - 0.45 * max(0.0, -d.z - 0.25)

    model.ball(Vector((0, 0.03, 0.08)), (0.41, 0.52, 0.21), plates, 5, dome)

    def hide(d, p):
        near, second = cells(p, 17.0)
        c = mix(skin, dark, smooth(0.10, 0.02, second - near) * 0.75)
        return mix(c, cream, smooth(0.0, -0.8, d.z))

    model.tube(curve(Vector((0, -0.40, 0.04)), Vector((0, -0.52, 0.05)), Vector((0, -0.60, 0.10)), 6),
               lambda t: 0.095, lambda t, v, p: hide(Vector((0, 0, math.sin(v * TAU))), p), sides=18, cap=False)
    model.ball(Vector((0, -0.67, 0.115)), (0.125, 0.165, 0.105), hide, 4)
    for side in (-1, 1):
        def iris(d, p, side=side):
            facing = d.x * side - d.y * 0.4
            c = mix(rgb("d9c06a"), rgb("08090a"), smooth(0.70, 0.80, facing))
            return mix(c, rgb("ffffff"), smooth(0.975, 0.99, d.x * side * 0.8 - d.y * 0.4 + d.z * 0.45))

        model.ball(Vector((side * 0.095, -0.735, 0.145)), (0.030, 0.034, 0.034), iris, 3)
    model.tube([Vector((0, 0.52, 0.04)), Vector((0, 0.60, 0.035)), Vector((0, 0.67, 0.03))],
               lambda t: 0.04 * (1 - t) + 0.008, lambda t, v, p: skin, sides=8)
    model.save("turtle")

    # Flippers reach out along +X from their shoulder.
    for name, length, wide, sweep in (("turtle-flipper", 0.62, 0.17, 0.30), ("turtle-paddle", 0.34, 0.13, 0.20)):
        part = Model()

        def at(u, v):
            angle = v * TAU
            chord = wide * math.sin(math.pi * min(0.97, u * 0.82 + 0.10))
            x = u * length
            y = sweep * u * u + math.cos(angle) * chord
            z = math.sin(angle) * 0.038 * (1 - u * 0.75)
            p = Vector((x, y, z))
            near, second = cells(p, 15.0)
            c = mix(skin, dark, smooth(0.12, 0.02, second - near) * 0.85)
            c = mix(c, cream, max(smooth(0.0, -0.9, math.sin(angle)), smooth(0.72, 1.0, math.cos(angle)) * 0.6))
            return p, c

        part.grid(20, 26, at, wrap=True)
        part.save(name)


def crab():
    random.seed(51)
    model = Model()
    deep, red, pale = rgb("8d1f12"), rgb("e8502a"), rgb("ffd8a8")

    def carapace(d, p):
        near, _ = cells(p, 26.0)
        c = mix(deep, red, d.z + fbm(p, 9.0) * 0.9)
        return mix(c, pale, max(smooth(0.18, 0.06, near) * 0.8, smooth(0.0, -0.7, d.z)))

    model.ball(Vector((0, 0, 0.11)), (0.17, 0.125, 0.065), carapace, 4,
               lambda d: fbm(d, 3.0) * 0.14 + 0.07 * abs(math.sin(math.atan2(d.y, d.x) * 9)) * (abs(d.z) < 0.2))

    def limb(points, thick):
        for a, b in zip(points, points[1:]):
            model.tube([a, a.lerp(b, 0.5), b], lambda t: thick * (1 - 0.35 * t) * (1 + 0.25 * math.sin(t * math.pi)),
                       lambda t, v, p: mix(red, deep, smooth(0.7, 1.0, t)) if thick > 0.014 else mix(deep, pale, t * 0.4),
                       sides=8)
            thick *= 0.75

    for side in (-1, 1):
        for i, y in enumerate((-0.035, 0.035, 0.095)):
            limb([Vector((side * 0.13, y, 0.10)), Vector((side * 0.24, y + i * 0.025, 0.135)),
                  Vector((side * 0.31, y + i * 0.045, 0.01))], 0.022)
        limb([Vector((side * 0.11, -0.07, 0.11)), Vector((side * 0.21, -0.14, 0.135)),
              Vector((side * 0.17, -0.22, 0.15))], 0.030)
        claw = Vector((side * 0.16, -0.25, 0.155))
        model.ball(claw, (0.050, 0.070, 0.042), carapace, 3)
        for lift, bend in ((0.022, 0.022), (-0.024, -0.010)):
            model.tube(curve(claw + Vector((0, -0.04, lift * 0.6)), claw + Vector((0, -0.095, lift + bend)),
                             claw + Vector((-side * 0.02, -0.13, lift * 0.2)), 6),
                       lambda t: 0.020 * (1 - t) + 0.003, lambda t, v, p: mix(red, pale, t), sides=7)
        eye = Vector((side * 0.045, -0.115, 0.205))
        model.tube([Vector((side * 0.04, -0.09, 0.14)), Vector((side * 0.043, -0.108, 0.175)), eye],
                   lambda t: 0.010, lambda t, v, p: red, sides=7, cap=False)
        model.ball(eye, (0.020, 0.020, 0.022),
                   lambda d, p: mix(rgb("0a0806"), rgb("ffffff"), smooth(0.93, 0.97, d.z * 0.7 - d.y * 0.7)), 3)
    model.save("crab")


def scallop(model, center, wide, deep, outer, inner, flip=1.0, ribs=13):
    """One valve of a ribbed shell, hinge at the back (+Y) of `center`."""
    for layer, lift, palette in ((0, 1.0, outer), (1, 0.78, inner)):
        def at(u, v):
            angle = (v - 0.5) * 2.5
            rib = abs(math.cos(v * ribs * math.pi))
            reach = wide * u * (1.0 + 0.07 * rib * u)
            x = math.sin(angle) * reach
            y = -math.cos(angle) * reach
            z = math.sin(math.pi * u * 0.92) * deep * lift * (1 + 0.22 * rib * (layer == 0)) * flip
            ring = 0.5 + 0.5 * math.sin(u * 30 + fbm(Vector((x, y, 0)), 8.0) * 4)
            c = mix(palette[0], palette[1], u * 0.8 + ring * 0.3)
            return center + Vector((x, y, z)), c * (0.78 + 0.22 * rib)

        model.grid(18, ribs * 6, at)


def clam():
    outer = (rgb("57427a"), rgb("b99ad0"))
    inner = (rgb("fff0f4"), rgb("f2a9bd"))
    base = Model()
    scallop(base, Vector((0, 0.30, 0.16)), 0.52, -0.15, outer, inner, 1.0, 9)
    base.ball(Vector((0, 0.02, 0.13)), (0.085, 0.085, 0.085),
              lambda d, p: mix(rgb("d8c8e8"), rgb("ffffff"), d.z * 0.6 + 0.6), 4)
    base.save("clam")
    lid = Model()
    scallop(lid, Vector((0, 0, 0)), 0.52, 0.17, outer, inner, 1.0, 9)
    lid.save("clam-lid")


def finds():
    shell = Model()
    scallop(shell, Vector((0, 0.13, 0.015)), 0.25, 0.07, (rgb("d97b52"), rgb("ffe4bd")), (rgb("fff4e0"), rgb("ffc9a0")))
    for side in (-1, 1):
        shell.ball(Vector((side * 0.045, 0.135, 0.022)), (0.05, 0.028, 0.012), lambda d, p: rgb("c9794f"), 2)
    shell.save("find-shell")

    glass = Model()
    for center, size, hue in ((Vector((0, 0, 0.08)), (0.13, 0.10, 0.09), "52e0b4"),
                              (Vector((0.13, -0.08, 0.045)), (0.07, 0.06, 0.05), "6cc4ff"),
                              (Vector((-0.11, -0.07, 0.035)), (0.05, 0.055, 0.04), "b8f78a")):
        glass.ball(center, size,
                   lambda d, p, hue=hue: mix(rgb(hue) * 0.45, rgb("f2fffb"), smooth(0.1, 0.9, d.z + noise.noise(p * 40))),
                   2, lambda d: noise.noise(d * 1.7) * 0.28)
    glass.save("find-glass")

    dollar = Model()
    base, mark, rim = rgb("e8d3a2"), rgb("8a6a3c"), rgb("fff3cf")

    def at(u, v):
        angle = v * TAU
        petal = (0.5 + 0.5 * math.cos(angle * 5 + math.pi / 2)) ** 3
        r = u * 0.18
        p = Vector((math.cos(angle) * r, math.sin(angle) * r, 0.045 * (1 - u ** 2.4) + 0.012))
        loop = smooth(0.10, 0.03, abs(u - (0.18 + petal * 0.42))) * smooth(0.12, 0.3, u)
        hole = smooth(0.06, 0.02, abs(u - 0.76)) * smooth(0.6, 0.9, petal)
        c = mix(base, rim, smooth(0.86, 0.96, u))
        near, _ = cells(p, 70.0)
        c = mix(c, mark, smooth(0.2, 0.05, near) * 0.35)
        return p, mix(c, mark, max(loop, hole))

    dollar.grid(36, 100, at, wrap=True)
    dollar.save("find-dollar")


def jelly(name, bell, rim_color, arm):
    random.seed(61)
    model = Model()
    top, edge, ribbon = rgb(bell), rgb(rim_color), rgb(arm)

    for scale, lift in ((1.0, 0.0), (0.82, -0.012)):
        def at(u, v):
            angle = v * TAU
            frill = 1 + 0.05 * math.cos(angle * 16) * u ** 3
            phi = u * 1.75
            r = math.sin(min(phi, 1.57)) * 0.26 * scale * frill * (1 - smooth(1.45, 1.75, phi) * 0.06)
            z = math.cos(phi) * 0.19 * scale + lift - 0.012 * math.cos(angle * 16) * u ** 4
            vein = smooth(0.90, 1.0, abs(math.cos(angle * 4))) * smooth(0.2, 0.7, u)
            c = mix(top, edge, u ** 2)
            c = mix(c, rgb("ffffff"), max(vein * 0.55, smooth(0.93, 1.0, u)))
            return Vector((math.cos(angle) * r, math.sin(angle) * r, z)), c

        model.grid(18, 64, at, wrap=True)
    for i in range(4):
        angle = i * TAU / 4 + 0.4
        start = Vector((math.cos(angle) * 0.05, math.sin(angle) * 0.05, 0.08))
        side = Vector((-math.sin(angle), math.cos(angle), 0))

        def at(u, v, start=start, side=side, angle=angle):
            across = v * 2 - 1
            wave = math.sin(u * 11 + angle) * 0.035 * u
            p = start + Vector((math.cos(angle) * 0.09 * u, math.sin(angle) * 0.09 * u, -0.48 * u))
            p += side * (across * 0.038 * (1 - u * 0.7) + wave)
            p += Vector((math.cos(angle), math.sin(angle), 0)) * math.sin(u * 34) * abs(across) * 0.018
            return p, mix(ribbon, rgb("ffffff"), smooth(0.6, 1.0, abs(across)))

        model.grid(20, 4, at)
    for i in range(24):
        angle = i * TAU / 24
        start = Vector((math.cos(angle) * 0.235, math.sin(angle) * 0.235, -0.015))
        length = random.uniform(0.28, 0.58)
        path = [start + Vector((math.cos(angle) * 0.02 * math.sin(t * 7 + i), math.sin(angle) * 0.02 * math.sin(t * 9 + i),
                                -length * t)) for t in (k / 10 for k in range(11))]
        model.tube(path, lambda t: 0.0045 * (1 - t) + 0.001, lambda t, v, p: mix(edge, rgb("ffffff"), t), sides=4)
    model.save(name)


def wreck():
    """Old timber half buried: ribs, a keel and a snapped mast."""
    random.seed(71)
    model = Model()
    dark, wood, moss = rgb("24180f"), rgb("73523a"), rgb("3f6b48")

    def grain(t, v, p):
        streak = noise.noise(Vector((p.x * 3, p.y * 40, p.z * 40)))
        c = mix(dark, wood, 0.55 + streak + fbm(p, 4.0))
        return mix(c, moss, smooth(0.08, 0.3, fbm(p, 2.6)))

    model.tube(curve(Vector((-1.15, 0, 0.06)), Vector((0, 0, 0.0)), Vector((1.2, 0, 0.26)), 24),
               lambda t: 0.085, grain, sides=8, bumps=0.25)
    for i in range(7):
        x = -0.85 + i * 0.30
        for side in (-1, 1):
            if random.random() < 0.18:
                continue
            tall = random.uniform(0.34, 0.80)
            path = curve(Vector((x, 0, 0.05)), Vector((x, side * 0.62, 0.02)),
                         Vector((x + random.uniform(-0.08, 0.08), side * random.uniform(0.45, 0.66), tall)), 14)
            model.tube(path, lambda t: 0.052 - t * 0.014, grain, sides=7, bumps=0.3)
    for side in (-1, 1):
        for level, (z, y) in enumerate(((0.12, 0.42), (0.27, 0.55))):
            start = -0.9 + random.uniform(-0.1, 0.2) + level * 0.1
            model.tube(curve(Vector((start, side * y, z)), Vector((start + 0.6, side * (y + 0.07), z + 0.03)),
                             Vector((start + random.uniform(1.0, 1.6), side * y, z - 0.02)), 16),
                       lambda t: 0.045, grain, sides=6, bumps=0.2)
    model.tube(curve(Vector((0.1, 0.05, 0.05)), Vector((0.35, 0.4, 0.75)), Vector((0.75, 0.95, 0.95)), 18),
               lambda t: 0.075 - t * 0.022, grain, sides=10, bumps=0.2)
    model.save("wreck")


def amphora():
    model = Model()
    clay, dark, band, moss = rgb("b3653c"), rgb("5a2c1c"), rgb("e0b57a"), rgb("4c7a55")
    keys = [(0, 0.035), (0.08, 0.10), (0.30, 0.17), (0.52, 0.185), (0.70, 0.12), (0.80, 0.062), (0.92, 0.062), (0.95, 0.095), (1.0, 0.09)]

    def at(u, v):
        angle = v * TAU
        r = interp(keys, u)
        p = Vector((math.cos(angle) * r, math.sin(angle) * r, u * 0.62))
        c = mix(dark, clay, 0.7 + fbm(p, 9.0))
        zig = 0.52 + 0.022 * math.asin(math.sin(angle * 9)) / 1.57
        c = mix(c, band, smooth(0.016, 0.006, abs(u - zig)))
        c = mix(c, dark, max(smooth(0.012, 0.004, abs(u - 0.60)), smooth(0.012, 0.004, abs(u - 0.43))))
        return p, mix(c, moss, smooth(0.05, 0.25, fbm(p, 5.0)) * smooth(0.6, 0.0, u))

    model.grid(48, 40, at, wrap=True)
    for side in (-1, 1):
        model.tube(curve(Vector((side * 0.06, 0, 0.56)), Vector((side * 0.24, 0, 0.56)), Vector((side * 0.155, 0, 0.38)), 10),
                   lambda t: 0.022, lambda t, v, p: mix(clay, dark, fbm(p, 12.0) + 0.3), sides=8)
    model.save("amphora")


def anchor_and_ladder():
    model = Model()
    iron, rust = rgb("2c3844"), rgb("8a4a2a")

    def metal(t, v, p):
        return mix(iron, rust, smooth(-0.02, 0.22, fbm(p, 9.0)))

    model.tube(curve(Vector((0, 0, 0.06)), Vector((0, 0, 0.3)), Vector((0, 0, 0.56)), 8), lambda t: 0.035, metal, sides=10)
    model.tube([Vector((-0.17, 0, 0.47)), Vector((0, 0, 0.47)), Vector((0.17, 0, 0.47))], lambda t: 0.024, metal, sides=8)
    ring = [Vector((math.cos(a) * 0.075, 0, 0.63 + math.sin(a) * 0.075)) for a in (i * TAU / 20 for i in range(21))]
    model.tube(ring, lambda t: 0.018, metal, sides=8, cap=False)
    for side in (-1, 1):
        model.tube(curve(Vector((0, 0, 0.07)), Vector((side * 0.25, 0, 0.02)), Vector((side * 0.27, 0, 0.24)), 10),
                   lambda t: 0.036 - t * 0.008, metal, sides=10)
        tip = Vector((side * 0.27, 0, 0.25))
        model.tube([tip - UP * 0.05, tip, tip + UP * 0.07], lambda t: 0.055 * (1 - t) + 0.004, metal, sides=4)
    model.save("anchor")

    ladder = Model()
    hemp, plank = rgb("c2a468"), rgb("8a5c34")
    for side in (-0.16, 0.16):
        path = [Vector((side + math.sin(i * 0.7) * 0.012, math.cos(i * 0.5) * 0.012, i * 0.08)) for i in range(57)]
        for twist in (0, math.pi):
            strand = [p + Vector((math.cos(i * 1.6 + twist), math.sin(i * 1.6 + twist), 0)) * 0.012 for i, p in enumerate(path)]
            ladder.tube(strand, lambda t: 0.014, lambda t, v, p, twist=twist: hemp * (1.0 if twist else 0.7), sides=6)
    for i in range(14):
        z = 0.16 + i * 0.31
        ladder.tube([Vector((-0.22, 0, z)), Vector((0, 0.006, z - 0.01)), Vector((0.22, 0, z))], lambda t: 0.028,
                    lambda t, v, p: mix(plank * 0.5, plank * 1.3, noise.noise(Vector((p.x * 4, p.y * 60, p.z * 60))) + 0.5),
                    sides=8)
    ladder.save("ladder")


def staghorn(name):
    random.seed(81)
    model = Model()
    base, mid, tip = rgb("4a3a2a"), rgb("9a7d52"), rgb("e4d8bc")

    def grow(start, way, length, thick, depth):
        stop = start + way * length
        bend = start.lerp(stop, 0.5) + Vector((random.uniform(-1, 1), random.uniform(-1, 1), 0.3)) * length * 0.16

        def color(t, _, p):
            c = mix(base, mid, (depth + t) / 2.6)
            c = mix(c, tip, smooth(0.55, 1.0, t) * (depth >= 2))
            near, _ = cells(p, 55.0)
            return mix(c, tip, smooth(0.3, 0.1, near) * 0.6)

        model.tube(curve(start, bend, stop, 6), lambda t: thick * (1 - t * 0.38), color, sides=8, bumps=0.7,
                   cap=depth >= 2)
        if depth < 2:
            for _ in range(random.randint(2, 3)):
                at = start.lerp(stop, random.uniform(0.45, 1.0))
                turn = Vector((random.uniform(-1, 1), random.uniform(-1, 1), random.uniform(0.15, 1.1)))
                grow(at, (way * 0.5 + turn.normalized()).normalized(), length * 0.7, thick * 0.65, depth + 1)

    for i in range(6):
        angle = i * TAU / 6 + random.uniform(-0.3, 0.3)
        way = Vector((math.cos(angle) * 0.8, math.sin(angle) * 0.8, random.uniform(0.5, 1.0))).normalized()
        grow(Vector((math.cos(angle) * 0.06, math.sin(angle) * 0.06, 0.02)), way, 0.24, 0.033, 0)
    model.save(name)


def pillar(name):
    random.seed(83)
    model = Model()
    deep, body, pale = rgb("3c2a33"), rgb("8a6670"), rgb("c4aaa2")
    model.ball(Vector((0, 0, 0.02)), (0.25, 0.22, 0.08), lambda d, p: deep, 3)
    for i in range(15):
        ring = 0.04 + 0.19 * math.sqrt(i / 15)
        angle = i * 2.39996
        foot = Vector((math.cos(angle) * ring, math.sin(angle) * ring, 0.02))
        tall = random.uniform(0.18, 0.48) * (1.15 - ring * 2)
        lean = Vector((math.cos(angle), math.sin(angle), 0)) * ring * 0.45
        wide = random.uniform(0.034, 0.05)

        def color(t, v, p):
            c = mix(deep, body, t * 1.5 + fbm(p, 13.0))
            near, _ = cells(p, 42.0)
            c = mix(c, deep, smooth(0.24, 0.1, near) * 0.7)
            return mix(c, pale, smooth(0.78, 1.0, t))

        model.tube(curve(foot, foot + UP * tall * 0.6, foot + lean + UP * tall, 12),
                   lambda t: wide * (0.85 + 0.2 * math.sin(t * 8 + i) * (1 - t)), color, sides=12, bumps=0.35)
    model.save(name)


def lettuce(name):
    """Thin folded plates standing in a rosette."""
    random.seed(87)
    model = Model()
    deep, body, edge = rgb("2e3224"), rgb("77784a"), rgb("cfc79a")
    for i in range(9):
        turn = i * 2.39996
        reach = 0.16 + 0.17 * random.random()
        tall = 0.10 + 0.22 * (1 - i / 9)

        def at(u, v, turn=turn, reach=reach, tall=tall, i=i):
            angle = turn + (v - 0.5) * 2.2
            frill = math.sin(v * 19 + i) * 0.035 * u + fbm(Vector((v * 4, u * 3, i)), 1.0) * 0.06 * u
            r = 0.02 + reach * u + frill
            z = tall * math.sin(u * 1.5) + frill * 0.8 + i * 0.004
            p = Vector((math.cos(angle) * r, math.sin(angle) * r, z))
            stripe = 0.5 + 0.5 * math.sin(u * 46 + fbm(p, 9.0) * 6)
            c = mix(deep, body, u * 1.3 + stripe * 0.25)
            return p, mix(c, edge, smooth(0.86, 1.0, u))

        model.grid(16, 30, at)
    model.save(name)


def sea_whip(name):
    random.seed(91)
    model = Model()
    deep, body, fleck = rgb("3a1c16"), rgb("8c4a34"), rgb("d8a884")
    for i in range(11):
        foot = Vector((random.gauss(0, 0.05), random.gauss(0, 0.05), 0))
        tall = random.uniform(0.45, 0.95)
        lean = Vector((random.uniform(-0.28, 0.28), random.uniform(-0.2, 0.2), 0))
        sway = Vector((random.uniform(-0.12, 0.12), random.uniform(-0.12, 0.12), 0))

        def color(t, v, p):
            near, _ = cells(p, 75.0)
            return mix(mix(deep, body, t * 2), fleck, smooth(0.32, 0.12, near) * 0.85)

        model.tube(curve(foot, foot + sway + UP * tall * 0.6, foot + lean + UP * tall, 22),
                   lambda t: 0.016 * (1 - t * 0.45), color, sides=7, bumps=0.6)
    model.save(name)


def barrel(name):
    model = Model()
    deep, body, lip = rgb("2c160f"), rgb("7c4a34"), rgb("b98a68")
    keys = [(0, 0.15), (0.2, 0.23), (0.6, 0.27), (0.9, 0.23), (1.0, 0.20)]

    def outer(u, v):
        angle = v * TAU
        rib = abs(math.sin(angle * 11 + fbm(Vector((u * 3, math.cos(angle), math.sin(angle))), 2.0) * 4))
        r = interp(keys, u) * (0.88 + 0.16 * rib)
        p = Vector((math.cos(angle) * r, math.sin(angle) * r, u * 0.50))
        r += fbm(p, 16.0) * 0.035
        p = Vector((math.cos(angle) * r, math.sin(angle) * r, p.z))
        near, _ = cells(p, 22.0)
        c = mix(deep, body, rib * 0.8 + u * 0.4 + fbm(p, 8.0))
        c = mix(c, deep, smooth(0.3, 0.12, near))
        return p, mix(c, lip, smooth(0.9, 1.0, u))

    model.grid(36, 132, outer, wrap=True)

    def inner(u, v):
        angle = v * TAU
        r = interp([(0, 0.21), (0.15, 0.16), (1.0, 0.07)], u) * (1 + 0.07 * math.sin(angle * 17))
        p = Vector((math.cos(angle) * r, math.sin(angle) * r, 0.50 - u * 0.34 + (u == 0) * 0.002))
        return p, mix(lip, deep * 0.3, u * 2.2)

    model.grid(16, 64, inner, wrap=True)
    model.save(name)


def ulva(name):
    """Broad ruffled sea lettuce."""
    random.seed(93)
    model = Model()
    deep, body = rgb("1e3a1c"), rgb("789048")
    for i in range(12):
        angle = i * 2.39996
        way = Vector((math.cos(angle) * 0.55, math.sin(angle) * 0.55, random.uniform(0.6, 1.2))).normalized()
        blade(model, Vector((math.cos(angle) * 0.03, math.sin(angle) * 0.03, 0)), way, random.uniform(0.20, 0.38),
              random.uniform(0.06, 0.10), deep, body, random.uniform(-1.0, 1.0), i * 1.7)
    model.save(name)


def red_algae(name):
    random.seed(97)
    model = Model()
    deep, body, tip = rgb("2a0c14"), rgb("74303c"), rgb("b4707a")

    def grow(start, way, length, depth):
        stop = start + way * length
        model.tube(curve(start, start.lerp(stop, 0.5) + UP * length * 0.12, stop, 3),
                   lambda t: 0.0075 - depth * 0.0017, lambda t, v, p: mix(mix(deep, body, depth / 2), tip, t * (depth >= 2)),
                   sides=4, cap=depth >= 3)
        if depth < 3:
            for _ in range(3):
                turn = Vector((random.uniform(-1, 1), random.uniform(-1, 1), random.uniform(0.0, 1.0))).normalized()
                grow(start.lerp(stop, random.uniform(0.4, 1.0)), (way + turn).normalized(), length * 0.7, depth + 1)

    for i in range(9):
        angle = i * 2.39996
        grow(Vector((0, 0, 0)), Vector((math.cos(angle) * 0.6, math.sin(angle) * 0.6, 0.8)).normalized(), 0.13, 0)
    model.save(name)


def mottle(p, dark, light, scale=11.0):
    near, second = cells(p, scale)
    c = mix(dark, light, smooth(-0.15, 0.3, fbm(p, scale * 0.6)))
    return mix(c, dark, smooth(0.08, 0.02, second - near) * 0.5)


def stingray():
    body = Model()
    dark, light, belly, spot = rgb("3d3a30"), rgb("837a62"), rgb("d8d2c0"), rgb("7fa0ac")

    def skin(p, up):
        c = mottle(p, dark, light)
        near, _ = cells(p, 9.0)
        c = mix(c, spot, smooth(0.22, 0.12, near) * 0.8)
        return mix(belly, c, smooth(-0.2, 0.1, up))

    def disc(u, v):
        angle = v * TAU
        y = -math.cos(u * math.pi) * 0.30
        half = math.sin(u * math.pi) * 0.14 + 0.004
        x = math.cos(angle) * half
        z = math.sin(angle) * math.sin(u * math.pi) ** 0.8 * (0.075 if math.sin(angle) > 0 else 0.03)
        p = Vector((x, y, z))
        return p, skin(p, math.sin(angle))

    body.grid(32, 32, disc, wrap=True)
    for side in (-1, 1):
        body.ball(Vector((side * 0.075, -0.16, 0.070)), (0.028, 0.034, 0.026),
                  lambda d, p: mix(light, rgb("0c0c08"), smooth(0.55, 0.8, d.z)), 3)
    body.tube(curve(Vector((0, 0.27, 0.0)), Vector((0, 0.55, 0.0)), Vector((0.05, 0.92, 0.03)), 20),
              lambda t: 0.024 * (1 - t) + 0.003, lambda t, v, p: mottle(p, dark, light), sides=8)
    body.save("ray")

    wing = Model()

    def at(u, v):
        angle = v * TAU
        # Out from the body to a swept, pointed tip.
        x = u * 0.46
        chord = 0.27 * (1 - u) ** 0.8 + 0.006
        y = 0.10 * u * u + math.cos(angle) * chord
        z = math.sin(angle) * (1 - u) * (0.035 if math.sin(angle) > 0 else 0.016)
        p = Vector((x, y, z))
        return p, skin(p, math.sin(angle))

    wing.grid(24, 32, at, wrap=True)
    wing.save("ray-wing")


def moray():
    model = Model()
    dark, light, pale = rgb("2c2a16"), rgb("7d7438"), rgb("c9bd84")

    def color(t, v, p):
        return mix(mottle(p, dark, light, 16.0), pale, smooth(0.3, 0.9, -math.sin(v * TAU)) * 0.5)

    path = curve(Vector((0, 0.30, -0.05)), Vector((0, 0.22, 0.34)), Vector((0, -0.10, 0.30)), 20)
    model.tube(path, lambda t: 0.085 - 0.02 * math.sin(t * math.pi), color, sides=20, cap=False)
    for lift, size, long in ((0.028, 0.064, 0.16), (-0.052, 0.040, 0.13)):
        def jaw(u, v, lift=lift, size=size, long=long):
            angle = v * TAU
            r = size * math.cos(u * 1.45)
            p = Vector((math.cos(angle) * r, -0.09 - u * long, 0.30 + lift + math.sin(angle) * r * 0.8 + lift * u * 0.5))
            inside = smooth(0.3, 0.9, -math.sin(angle) * (1 if lift > 0 else -1))
            return p, mix(color(0, v, p), rgb("5a2420"), inside)

        model.grid(10, 20, jaw, wrap=True)
    for side in (-1, 1):
        model.ball(Vector((side * 0.050, -0.155, 0.355)), (0.017, 0.017, 0.017),
                   lambda d, p: mix(rgb("c8b050"), rgb("070705"), smooth(0.4, 0.7, -d.y * 0.6 + abs(d.x) * 0.6)), 3)
    for k in range(5):
        for side in (-1, 1):
            foot = Vector((side * 0.028 * (1 - k / 8), -0.12 - k * 0.024, 0.306))
            model.tube([foot, foot - UP * 0.010, foot - UP * 0.020], lambda t: 0.0045 * (1 - t) + 0.0004,
                       lambda t, v, p: rgb("e8e2cc"), sides=4)
    model.save("moray", 0.8)


def octopus():
    random.seed(101)
    model = Model()
    dark, light, sucker = rgb("5a2a22"), rgb("a96a52"), rgb("dcc0ac")

    def skin(p):
        c = mottle(p, dark, light, 19.0)
        near, _ = cells(p, 40.0)
        return mix(c, sucker, smooth(0.16, 0.06, near) * 0.45)

    model.ball(Vector((0, 0.07, 0.19)), (0.13, 0.16, 0.14), lambda d, p: skin(p), 5,
               lambda d: fbm(d, 4.0) * 0.12 + fbm(d, 12.0, 2) * 0.08)
    for side in (-1, 1):
        eye = Vector((side * 0.085, -0.055, 0.225))
        model.ball(eye, (0.040, 0.040, 0.040), lambda d, p: skin(p), 3)

        def iris(d, p, side=side):
            facing = d.x * side * 0.6 - d.y * 0.8
            c = mix(skin(p), rgb("c9a860"), smooth(0.5, 0.65, facing))
            return mix(c, rgb("08060a"), smooth(0.8, 0.9, facing) * smooth(0.35, 0.15, abs(d.z)))

        model.ball(eye + Vector((side * 0.012, -0.018, 0.008)), (0.028, 0.028, 0.028), iris, 4)
    for i in range(8):
        angle = i * TAU / 8 + 0.35
        out_ = Vector((math.cos(angle), math.sin(angle), 0))
        side = Vector((-out_.y, out_.x, 0))
        long = random.uniform(0.42, 0.58)
        curl = random.choice((-1, 1))
        path = []
        for k in range(29):
            t = k / 28
            wind = math.sin(t * 5 + i) * 0.05 + smooth(0.6, 1.0, t) * curl * 0.10 * math.sin((t - 0.6) * 9)
            z = 0.13 * (1 - smooth(0.0, 0.45, t)) + 0.028 + smooth(0.75, 1.0, t) * random.uniform(0.03, 0.05)
            path.append(out_ * (0.06 + long * t) + side * wind + UP * z)

        def color(t, v, p):
            c = skin(p)
            row = smooth(0.5, 0.85, abs(math.sin(t * 60)))
            return mix(c, sucker, smooth(0.2, 0.7, -math.sin(v * TAU)) * (0.4 + 0.6 * row))

        model.tube(path, lambda t: 0.040 * (1 - t) ** 0.8 + 0.004, color, sides=12, bumps=0.2)
    model.save("octopus", 0.8)


def seahorse():
    model = Model()
    dark, light, pale = rgb("5a3c18"), rgb("b08a44"), rgb("e2cf9a")
    spine = [(0.05, 0.02), (0.01, 0.055), (-0.04, 0.035), (-0.035, -0.015), (0.01, -0.01), (0.015, 0.05),
             (-0.005, 0.12), (-0.035, 0.19), (-0.015, 0.26), (0.02, 0.32), (0.01, 0.38), (-0.02, 0.41)]
    wide = [0.006, 0.009, 0.013, 0.016, 0.020, 0.028, 0.042, 0.058, 0.050, 0.030, 0.038, 0.040]
    path, girth = [], []
    for i in range(len(spine) - 1):
        for k in range(8):
            t = k / 8
            a, b = Vector((0, *spine[i])), Vector((0, *spine[i + 1]))
            path.append(a.lerp(b, t))
            girth.append(wide[i] + (wide[i + 1] - wide[i]) * t)

    def color(t, v, p):
        ridge = smooth(0.6, 1.0, math.sin(t * 150))
        return mix(mottle(p, dark, light, 30.0), pale, ridge * 0.55)

    model.tube(path, lambda t: girth[round(t * (len(girth) - 1))] * (1 + 0.14 * max(0.0, math.sin(t * 150))),
               color, sides=14)
    head = path[-1]
    model.ball(head + Vector((0, -0.012, 0.012)), (0.035, 0.048, 0.038), lambda d, p: color(0.3, 0, p), 4)
    model.tube(curve(head + Vector((0, -0.05, 0.008)), head + Vector((0, -0.09, -0.004)),
                     head + Vector((0, -0.125, -0.018)), 8),
               lambda t: 0.014 - t * 0.004, lambda t, v, p: mix(light, pale, t), sides=10)
    for side in (-1, 1):
        model.ball(head + Vector((side * 0.031, -0.028, 0.022)), (0.010, 0.011, 0.011),
                   lambda d, p: mix(pale, rgb("050403"), smooth(0.3, 0.6, abs(d.x))), 3)
    for i in range(5):
        foot = head + Vector((0, 0.0 + i * 0.012, 0.035 - i * 0.008))
        model.tube([foot, foot + Vector((0, 0.008, 0.016)), foot + Vector((0, 0.018, 0.028))],
                   lambda t: 0.005 * (1 - t) + 0.0006, lambda t, v, p: pale, sides=4)
    fin(model, Vector((0, 0.035, 0.22)), Vector((0, 0.02, 0.12)), Vector((0, 0.10, 0.23)), Vector((0, 0.085, 0.10)),
        light, pale, 8)
    model.save("seahorse", 0.8)


def cucumber(name):
    random.seed(103)
    model = Model()
    dark, light, wart = rgb("241810"), rgb("6e4c30"), rgb("c09a70")
    path = curve(Vector((-0.20, 0, 0.045)), Vector((0, 0.09, 0.06)), Vector((0.20, 0, 0.045)), 24)
    model.tube(path, lambda t: 0.058 * math.sin(math.pi * (0.06 + 0.88 * t)) ** 0.5,
               lambda t, v, p: mottle(p, dark, light, 18.0), sides=20, bumps=0.3)
    for i in range(46):
        k = random.randint(2, 21)
        angle = random.uniform(-0.3, math.pi + 0.3)
        way = Vector((0, math.cos(angle), math.sin(angle)))
        foot = path[k] + way * 0.050
        model.tube([foot, foot + way * 0.014, foot + way * 0.026], lambda t: 0.009 * (1 - t) + 0.001,
                   lambda t, v, p: mix(light, wart, t), sides=5)
    model.save(name)


def conch(name):
    model = Model()
    cream, brown, lip = rgb("d8c8a4"), rgb("7a5432"), rgb("d8a494")

    def at(u, v):
        turns = u * 3.6 * TAU
        grow = 0.012 + 0.085 * u ** 1.7
        angle = v * TAU
        ring = grow * 1.05
        x = (ring + math.cos(angle) * grow) * math.cos(turns)
        y = (ring + math.cos(angle) * grow) * math.sin(turns)
        z = 0.11 - u * 0.085 + math.sin(angle) * grow * 0.85
        knob = max(0.0, math.sin(turns * 5)) ** 3 * smooth(0.5, 1.0, math.sin(angle)) * grow * 0.45
        p = Vector((x, y, z + knob))
        band = smooth(0.35, 0.9, math.sin(u * 190 + fbm(p, 20.0) * 5))
        c = mix(cream, brown, band * 0.8 + fbm(p, 30.0))
        return p, mix(c, lip, smooth(0.93, 1.0, u))

    model.grid(150, 24, at, wrap=True)
    model.save(name)


def more_fish():
    pale, ink, straw = rgb("e8e2d0"), rgb("181410"), rgb("c8a448")

    def butterfly(u, up, p):
        c = mix(pale, straw, smooth(0.5, 0.9, u) + smooth(0.3, 0.9, -up) * 0.4)
        c = mix(c, c * 0.6, smooth(0.6, 1.0, abs(math.sin((u * 1.6 + up * 0.55) * 22))) * 0.5)
        return mix(c, ink, max(smooth(0.035, 0.02, abs(u - 0.16)), smooth(0.05, 0.02, abs(u - 0.82))))

    fish("fish-butterfly", 0.165, 0.040, butterfly, straw, ink, dorsal=0.8)

    silver, olive, rose = rgb("b8bcb4"), rgb("5c6450"), rgb("a8705c")

    def snapper(u, up, p):
        c = mix(silver, olive, smooth(-0.1, 0.8, up))
        c = mix(c, rose, smooth(0.15, 0.35, fbm(p, 12.0)))
        return mix(c, olive * 0.5, smooth(0.5, 0.9, math.sin(u * 30)) * smooth(-0.2, 0.3, up) * 0.6)

    fish("fish-snapper", 0.100, 0.062, snapper, olive, rose, dorsal=0.9)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    out.mkdir(parents=True, exist_ok=True)
    rock("rock-a", 1, 0.42)
    rock("rock-b", 2, 0.30)
    rock("rock-c", 3, 0.56)
    branch_coral("coral-red", 3, "4a2028", "9c5456", "dcc0b0")
    branch_coral("coral-gold", 14, "4c3418", "a8834a", "ddcc9c")
    brain_coral("coral-brain")
    fan_coral("coral-fan")
    table_coral("coral-table")
    sponge("sponge")
    anemone("anemone")
    kelp("kelp-a", 2, "12402a", "6fb83a")
    kelp("kelp-b", 8, "24401a", "c2a530")
    seagrass("seagrass")
    starfish("starfish")
    urchin("urchin")
    fishes()
    more_fish()
    staghorn("coral-staghorn")
    pillar("coral-pillar")
    lettuce("coral-lettuce")
    sea_whip("sea-whip")
    barrel("sponge-barrel")
    ulva("ulva")
    red_algae("algae-red")
    stingray()
    moray()
    octopus()
    seahorse()
    cucumber("cucumber")
    conch("conch")
    turtle()
    crab()
    clam()
    finds()
    jelly("jelly-pink", "b88a9c", "e0ccd4", "c8a4b4")
    jelly("jelly-blue", "8094b4", "ccd8e4", "a8b4c8")
    wreck()
    amphora()
    anchor_and_ladder()


if __name__ == "__main__":
    main()
