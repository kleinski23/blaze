"""The finer hand the decorations are made with: `kit(base)` is the farm's `Kit`, softened.

Rounded edges, round turnings, leaves in place of green balls, contact shade, and the joiner's
and upholsterer's parts the furniture is put together from. `base` is what running
`model-buildings.py` gives. The buildings keep the plain kit.
"""
import math
import runpy
from collections import defaultdict
from pathlib import Path

from mathutils import Vector, noise
from mathutils.bvhtree import BVHTree

LYING = runpy.run_path(str(Path(__file__).with_name("town-finish.py")))["LYING"]
# Faces meeting more gently than this are one curved surface.
CREASE = math.cos(math.radians(56))
SKY = [Vector((math.cos(i * math.pi / 4), math.sin(i * math.pi / 4), 0.85)).normalized()
       for i in range(8)]


def finish(clump, mesh, lit=lambda mat: not mat["matte"], wooden=()):
    """Rounds the shading, blends the colours of soft parts and darkens where things meet."""
    corners = defaultdict(list)
    for poly in mesh.polygons:
        for loop, vertex in zip(poly.loop_indices, poly.vertices):
            corners[tuple(round(v, 5) for v in mesh.vertices[vertex].co)].append((poly.index, loop))
    paint = mesh.color_attributes["Color"].data
    flats, soft = clump.flats, clump.soft
    normals = [None] * len(mesh.loops)
    colours = {}
    for shared in corners.values():
        for face, loop in shared:
            own = mesh.polygons[face].normal
            near = [mesh.polygons[f] for f, _ in shared if mesh.polygons[f].normal.dot(own) > CREASE]
            # The broad faces of a block stay flat, and only its worn edges turn.
            near = [p for p in near if p.index in flats] or near
            total = sum((p.normal * p.area for p in near), Vector())
            normals[loop] = total.normalized() if total.length > 1e-12 else own
            if face in soft:
                tones = [paint[l].color for f, l in shared if f in soft]
                colours[loop] = [sum(t[i] for t in tones) / len(tones) for i in range(3)]
    tree = BVHTree.FromPolygons(clump.points, clump.faces)
    for poly, slot in zip(mesh.polygons, clump.slots):
        mat = clump.mats[slot]
        if lit(mat):
            continue
        points = [mesh.vertices[i].co for i in poly.vertices]
        lie = max(math.hypot(a.x - b.x, a.y - b.y) for a in points for b in points)
        rise = max(p.z for p in points) - min(p.z for p in points)
        level = LYING if mat in wooden and lie > rise * 1.6 else 1
        rays = [d for d in SKY if d.dot(poly.normal) > 0.05]
        for loop, p in zip(poly.loop_indices, points):
            origin = p + poly.normal * 0.012
            blocked = sum(tree.ray_cast(origin, d, 0.3)[0] is not None for d in rays)
            dark = 1.08 - 0.40 * blocked / max(1, len(rays)) - 0.12 * max(0, 1 - p.z * 4)
            colour = colours.get(loop, paint[loop].color[:3])
            paint[loop].color = (*(min(1, c * dark) for c in colour), level)
    mesh.normals_split_custom_set(normals)


def kit(base):
    P, material, limb = base["P"], base["material"], base["limb"]
    Kit = base["Kit"]
    Plain = type(Kit(0).c)
    ball = base["ball"]

    class Clay(Plain):
        def __init__(self):
            super().__init__()
            # Faces of a block that stay flat, and faces whose colours run together.
            self.flats, self.soft = set(), set()
            self.wooden = []

        def build(self, name):
            import bpy
            super().build(name)
            finish(self, bpy.data.objects[name].data, wooden=self.wooden)

    class Fine(Kit):
        def __init__(self, seed):
            super().__init__(seed)
            self.c = Clay()
            self.c.wooden = [*self.timber, *self.plank]
            self.linen = [material(f"Linen {i}", c) for i, c in enumerate(("EFE3C8", "E5D6B5", "F6EDD8"))]

        def block(self, at, size, mats, bevel=0.025, roll=0.0, yaw=0.0, pitch=0.0):
            start = len(self.c.faces)
            super().block(at, size, mats, bevel * 1.35, roll, yaw, pitch)
            self.c.flats.update(range(start, start + 6))

        def rod(self, a, b, radius, mats, sides=7, end=None):
            self.path([a, b], [radius, radius if end is None else end], mats, sides)

        def path(self, points, radii, mats, sides=7):
            thick = max(radii)
            sides = max(sides, 16 if thick > 0.08 else 11 if thick > 0.025 else 7 if thick > 0.012 else 5)
            mat = self.pick(mats)
            limb(self.c, [P(*p) for p in points], radii, mat, sides, cap=mat)

        def lathe(self, at, rings, mats, sides=14, yaw=0.0):
            if sides > 6:
                wide = max(r for _, r in rings)
                sides = max(sides, 26 if wide > 0.2 else 20 if wide > 0.09 else 14)
            super().lathe(at, rings, mats, sides, yaw)

        def blob(self, at, radii, mats, level=2, lumps=0.12):
            """A smooth lump; leaves come as a puff of leaves, and blossom as a flower."""
            wide = max(radii)
            if mats is self.bloom:
                self.flower(at, wide * 1.5, self.pick(mats))
                return
            leafy = mats is self.leaf or mats is self.ivy
            start = len(self.c.faces)
            size = [r * (0.84 if leafy else 1) for r in radii]
            ball(self.c, P(*at), (size[0], size[2], size[1]), mats if isinstance(mats, list) else [mats],
                 self.rng, max(level, 2) if wide > 0.045 else 1, min(lumps, 0.12))
            self.c.soft.update(range(start, len(self.c.faces)))
            if leafy and wide > 0.05:
                for _ in range(min(70, 16 + round(1500 * wide * wide))):
                    d = Vector([self.rng.gauss(0, 1) for _ in range(3)]).normalized()
                    spot = [c + d[i] * radii[i] * self.rng.uniform(0.84, 1.0) for i, c in enumerate(at)]
                    self.leaf_at(spot, d + Vector((0, 0.4, 0)), max(0.032, wide * 0.42), mats)

        def flower(self, at, size, petal, heart=None, petals=6):
            """An open flower, its face turned up and a little outward."""
            self.c.head(P(*at), size, petals, petal, heart or self.brass, 0.45)

        # Joinery.

        def turned(self, at, height, radius, mats):
            """A turned leg or post: a foot, a swelling, a ring and a square-cut head."""
            shape = ((0, 0.62), (0.03, 0.80), (0.08, 0.55), (0.13, 0.52), (0.32, 0.92), (0.50, 0.98),
                     (0.64, 0.66), (0.67, 0.62), (0.69, 0.98), (0.74, 0.98), (0.76, 0.66), (0.80, 0.70))
            x, y, z = at
            mat = self.pick(mats)
            self.lathe(at, [(h * height, r * radius) for h, r in shape], mat)
            self.block((x, y + height * 0.9, z), (radius * 1.9, height * 0.2, radius * 1.9), mat, 0.01)

        def boards(self, at, size, mats, count, along="x", gap=0.006, bevel=0.012):
            """A top or side of separate boards lying `along` an axis, side by side across it."""
            x, y, z = at
            w, h, d = size
            for i in range(count):
                t = (i + 0.5) / count - 0.5
                mat = mats[(i * 2 + 1) % len(mats)] if isinstance(mats, list) else mats
                if along == "x":
                    self.block((x, y, z + t * d), (w, h, d / count - gap), mat, bevel)
                elif along == "z":
                    self.block((x + t * w, y, z), (w / count - gap, h, d), mat, bevel)
                else:
                    self.block((x + t * w, y, z), (w / count - gap, h, d), mat, bevel)

        def panel(self, at, size, frame, field, rail=0.06, knob=None):
            """A framed door or drawer front facing +Z, with a raised field and maybe a knob."""
            x, y, z = at
            w, h, d = size
            for side in (-1, 1):
                self.block((x + side * (w - rail) / 2, y, z), (rail, h, d), frame, 0.008)
                self.block((x, y + side * (h - rail) / 2, z), (w - rail * 1.9, rail, d), frame, 0.008)
            self.block((x, y, z - d * 0.25), (w - rail * 1.6, h - rail * 1.6, d * 0.5), field, 0.004)
            if w > rail * 4 and h > rail * 4:
                self.block((x, y, z + d * 0.02), (w - rail * 3.2, h - rail * 3.2, d * 0.7), field, 0.014)
            if knob:
                self.knob((x + knob[0], y + knob[1], z + d / 2))

        def knob(self, at, size=0.024):
            x, y, z = at
            self.rod((x, y, z - 0.005), (x, y, z + size * 0.9), size * 0.45, self.brass)
            self.blob((x, y, z + size * 1.3), (size, size, size * 0.8), self.brass, 2, 0)

        # Upholstery.

        def cushion(self, at, size, mats, square=0.42, sag=0.0, roll=0.0, pitch=0.0, piping=None):
            """A stuffed cushion `size` across, plumper as `square` nears 1; `sag` dents the top."""
            from mathutils import Matrix
            turn = Matrix.Rotation(-roll, 3, "Y") @ Matrix.Rotation(pitch, 3, "X")
            # One that stands on its edge is stuffed front to back, its seam round the outside.
            stands = size[2] < size[1] * 0.75
            half = [s / 2 for s in ((size[0], size[2], size[1]) if stands else size)]
            mat = self.pick(mats)
            around, up = 24, 9

            def bend(v, e):
                return math.copysign(abs(v) ** e, v)

            def point(i, j):
                a, b = math.tau * i / around, math.pi * (j / up - 0.5)
                rim = bend(math.cos(b), square * 0.9)
                x, z = bend(math.cos(a), square) * rim, bend(math.sin(a), square) * rim
                y = bend(math.sin(b), 0.8)
                if y > 0:
                    y -= sag * (1 - x * x) * (1 - z * z)
                x, y, z = x * half[0], y * half[1], z * half[2]
                return P(*at) + turn @ (P(x, -z, y) if stands else P(x, y, z))

            start = len(self.c.faces)
            for j in range(up):
                for i in range(around):
                    quad = [point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j)]
                    if j == 0:
                        quad = quad[1:] if (quad[0] - quad[3]).length < 1e-6 else quad
                    elif j == up - 1 and (quad[1] - quad[2]).length < 1e-6:
                        quad = [quad[0], quad[1], quad[3]]
                    self.c.face(quad, mat)
            self.c.soft.update(range(start, len(self.c.faces)))
            if piping:
                rim = [point(i, up / 2) for i in range(around + 1)]
                limb(self.c, rim, [0.011] * len(rim), self.pick(piping), 6)

        def cloth(self, shape, mats, across=16, down=12, thick=0.014):
            """A cloth whose place at (u, v), each 0 to 1, is `shape(u, v)`; `mats` may vary likewise."""
            grid = [[Vector(shape(i / across, j / down)) for i in range(across + 1)] for j in range(down + 1)]
            for j in range(down):
                for i in range(across):
                    mat = mats((i + 0.5) / across, (j + 0.5) / down) if callable(mats) else self.pick(mats)
                    quad = [grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]]
                    face = [P(*v) for v in quad]
                    if (face[1] - face[0]).cross(face[2] - face[0]).dot(P(0, 1, 0.4)) < 0:
                        face = face[::-1]
                    self.c.face(face, mat)
            edge = ([grid[0][i] for i in range(across + 1)] + [grid[j][across] for j in range(1, down + 1)]
                    + [grid[down][i] for i in range(across - 1, -1, -1)] + [grid[j][0] for j in range(down - 1, -1, -1)])
            hem = mats(0.01, 0.01) if callable(mats) else self.pick(mats)
            limb(self.c, [P(*v) for v in edge], [thick / 2] * len(edge), hem, 6)

        def woven(self, width, depth, pattern, fringe=None, cell=0.05, rise=0.018):
            """A knotted rug: `pattern(x, z)` gives the wool at each knot. Tassels at the two ends."""
            nx, nz = round(width / cell), round(depth / cell)
            sx, sz = width / nx, depth / nz

            def high(i, j):
                edge = min(i, j, nx - i, nz - j)
                wave = noise.noise(Vector((i * 0.35, j * 0.35, 3))) * 0.003
                return 0.004 if edge == 0 else rise + wave

            for i in range(nx):
                for j in range(nz):
                    mat = pattern((i + 0.5) * sx - width / 2, (j + 0.5) * sz - depth / 2)
                    if mat is None:
                        continue
                    self.c.face([P(-width / 2 + a * sx, high(a, b), -depth / 2 + b * sz)
                                 for a, b in ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))], self.pick(mat))
            if fringe:
                for side in (-1, 1):
                    for i in range(round(depth / 0.045)):
                        z = -depth / 2 + (i + 0.5) * 0.045
                        tip = (side * (width / 2 + 0.07), 0.006, z + self.rng.uniform(-0.012, 0.012))
                        self.rod((side * width / 2, 0.012, z), tip, 0.009, fringe, end=0.013)

        # Things that stand about.

        def book(self, at, size, mat, lean=0.0):
            """An upright book, spine to +Z: `size` is thickness, height and depth."""
            x, y, z = at
            w, h, d = size
            self.block((x, y + h / 2, z), (w, h, d), mat, 0.008, roll=lean)
            if not lean:
                self.block((x, y + h, z - 0.008), (w * 0.72, 0.006, d * 0.9), self.linen[0], 0.002)
                for up in (0.2, 0.8):
                    self.block((x, y + h * up, z + d / 2), (w * 0.9, 0.012, 0.006), self.brass, 0.002)

        def books(self, x0, x1, y, z, tall, depth):
            """A run of books from `x0`, stopping short of `x1`, the last one leaning."""
            shades = [self.red[0], self.red[1], self.teal[0], self.teal[1], self.linen[1], self.tile[2],
                      self.plank[0], self.timber[2]]
            x = x0
            while x < x1:
                w = self.rng.uniform(0.035, 0.065)
                h = tall * self.rng.uniform(0.72, 1)
                last = x + w * 3 > x1
                self.book((x + w / 2 + (0.035 if last else 0), y, z), (w, h, depth), self.pick(shades),
                          -0.2 if last else 0)
                x += w + 0.004

        def jar(self, at, size, mat, lid=None, label=True):
            """A stoneware jar with a turned lid and a paper label."""
            x, y, z = at
            self.lathe(at, [(h * size, r * size) for h, r in
                            ((0, 0.34), (0.05, 0.40), (0.55, 0.42), (0.72, 0.34), (0.78, 0.30))], mat)
            self.lathe((x, y + 0.78 * size, z), [(h * size, r * size) for h, r in
                       ((0, 0.34), (0.08, 0.35), (0.12, 0.20), (0.16, 0.08), (0.24, 0.09))], lid or self.plank[1])
            if label:
                self.block((x, y + 0.34 * size, z + 0.40 * size), (0.36 * size, 0.24 * size, 0.05 * size),
                           self.linen[2], 0.004)

        def vessel(self, at, rings, mat, soil=True):
            """A pot with a rolled lip and a real hollow, filled to just under the lip."""
            high, wide = rings[-1]
            lip = max(0.012, wide * 0.10)
            self.lathe(at, [*rings[:-1], (high - lip * 2.2, wide * 0.94), (high - lip * 2, wide * 1.04),
                            (high - lip * 0.4, wide * 1.06), (high, wide), (high - lip * 0.1, wide * 0.90),
                            (high - lip * 1.6, wide * 0.86)], mat)
            if soil:
                x, y, z = at
                dirt = material("Potting soil", "3B2A1E")
                self.lathe((x, y + high - lip * 1.6, z), [(0, wide * 0.87), (0.012, wide * 0.5), (0.016, wide * 0.1)],
                           dirt)

        def pot(self, x, z, size=1.0, y=0.0):
            self.vessel((x, y, z), [(0, 0.088 * size), (0.015 * size, 0.098 * size), (0.22 * size, 0.142 * size)],
                        self.clay)
            top = y + 0.2 * size
            for i in range(5):
                a, far = i * 2.4 + x * 9, (0.05 + 0.02 * i) * size
                spot = (x + math.cos(a) * far, top + (0.17 - 0.018 * i) * size, z + math.sin(a) * far)
                self.blob(spot, (0.075 * size, 0.07 * size, 0.075 * size), self.leaf, 1)
                if self.rng.random() > 0.35:
                    self.flower((spot[0], spot[1] + 0.07 * size, spot[2]), 0.05 * size, self.pick(self.bloom))

        def frond(self, root, tip, width, mats, lift=0.12, pairs=9):
            """An arching stem set with leaflets both sides, longest in the middle."""
            root, tip = Vector(root), Vector(tip)

            def at(t):
                return root.lerp(tip, t) + Vector((0, math.sin(t * math.pi) * lift, 0))

            mat = self.pick(mats)
            self.path([at(i / 6) for i in range(7)], [0.012 - 0.0014 * i for i in range(7)], mat, 5)
            for i in range(1, pairs + 1):
                t = i / pairs
                ahead = (at(min(1, t + 0.02)) - at(t - 0.02)).normalized()
                side = ahead.cross(Vector((0, 1, 0))).normalized()
                reach = width * math.sin(math.pi * (0.18 + 0.76 * t))
                for s in (-1, 1):
                    end = at(t) + (side * s + ahead * 0.55).normalized() * reach - Vector((0, reach * 0.22, 0))
                    middle = at(t).lerp(end, 0.45) + Vector((0, reach * 0.06, 0))
                    wide = ahead * reach * 0.17
                    self.c.face([P(*at(t)), P(*(middle - wide)), P(*end), P(*(middle + wide))], mat)

        def broad(self, root, tip, width, mats, bend=0.10):
            """One broad leaf with a folded rib, arching from `root` to `tip`."""
            root, tip = Vector(root), Vector(tip)
            ahead = (tip - root).normalized()
            side = ahead.cross(Vector((0, 1, 0)))
            side = side.normalized() if side.length > 1e-4 else Vector((1, 0, 0))
            mat = self.pick(mats)
            steps = 6
            ribs = []
            for i in range(steps + 1):
                t = i / steps
                middle = root.lerp(tip, t) + Vector((0, math.sin(t * math.pi) * bend, 0))
                w = width * math.sin(math.pi * min(1, 0.06 + t * 0.94)) ** 0.8
                ribs.append((middle, middle + side * w + Vector((0, w * 0.32, 0)),
                             middle - side * w + Vector((0, w * 0.32, 0))))
            for (m0, a0, b0), (m1, a1, b1) in zip(ribs, ribs[1:]):
                self.c.face([P(*m0), P(*m1), P(*a1), P(*a0)], mat)
                self.c.face([P(*m0), P(*b0), P(*b1), P(*m1)], mat)

        def flame(self, at, height, mats):
            x, y, z = at
            self.lathe(at, [(h * height, r * height) for h, r in
                            ((0, 0.10), (0.12, 0.20), (0.32, 0.22), (0.6, 0.12), (0.85, 0.04), (1, 0.004))], mats)

        def shade(self, at, low, high, height, mats, trim=None, folds=18):
            """A pleated lampshade with a hem top and bottom."""
            x, y, z = at
            for i in range(folds * 2):
                spots = []
                for j, (h, r) in ((i, (0, low)), (i, (height, high)), (i + 1, (height, high)), (i + 1, (0, low))):
                    a = math.pi * j / folds
                    r *= 1.0 if j % 2 else 0.95
                    spots.append(P(x + math.cos(a) * r, y + h, z + math.sin(a) * r))
                self.c.face(spots, self.pick(mats))
            for h, r in ((0, low), (height, high)):
                self.lathe((x, y + h - 0.01, z), [(0, r * 0.98), (0.004, r * 1.02), (0.018, r * 1.02), (0.022, r * 0.97)],
                           trim or self.brass, 24)

    return Fine
