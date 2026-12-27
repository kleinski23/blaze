"""Build the farm's buildings and boat in the chunky storybook style, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-buildings.py -- [name ...]

Positions are written as the game sees them: x right, y up, z toward the front door.
"""
import math
import random
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

root = Path(__file__).resolve().parents[1]
assets = root / "assets/farm"
world = runpy.run_path(str(Path(__file__).with_name("model-world.py")))
Clump, material, ball, limb = (world[n] for n in ("Clump", "material", "ball", "limb"))


def P(x, y, z):
    return Vector((x, -z, y))


def glow(name, hex_color, strength):
    mat = material(name, hex_color, 0.4)
    shader = mat.node_tree.nodes["Principled BSDF"]
    shader.inputs["Emission Color"].default_value = mat.diffuse_color
    shader.inputs["Emission Strength"].default_value = strength
    return mat


class Kit:
    def __init__(self, seed):
        self.c, self.rng = Clump(), random.Random(seed)

        def tones(name, *colors):
            return [material(f"{name} {i}", color) for i, color in enumerate(colors)]

        self.plaster = tones("Plaster", "E9D3A6", "E1C796", "EEDAB0")
        self.timber = tones("Timber", "7A4C2F", "6B4028", "865737")
        self.plank = tones("Plank", "B4824F", "A57343", "C2915C")
        self.stone = tones("Masonry", "968E82", "ABA293", "837D74", "BCB29F")
        self.tile = tones("Green tile", "4F7357", "5F8561", "456650", "6D9368")
        self.red = tones("Red tile", "B5523C", "A84632", "C4644A")
        self.teal = tones("Painted teal", "3E7A72", "356C66", "488880")
        self.leaf = tones("Sprig", "5C8A37", "7BA545", "96B955")
        self.bloom = tones("Blossom", "D9606A", "F2E3BC", "9B7BC0", "EDB23A")
        self.ivy = tones("Ivy", "3F6B33", "4E7D38", "6A9A45", "86AD4C")
        self.iron = material("Black iron", "3A3F40", 0.6)
        self.brass = material("Warm brass", "C59A4C", 0.45)
        self.cream = material("Cream paint", "F3E6C4")
        self.glass = glow("Lit window", "FFC766", 0.55)
        self.clay = material("Terracotta", "B4683F")

    def pick(self, mats):
        return mats if not isinstance(mats, list) else self.rng.choice(mats)

    def solid(self, faces, mat):
        """Faces of a convex part, turned to face outward."""
        middle = sum((v for f in faces for v in f), Vector()) / sum(len(f) for f in faces)
        for face in faces:
            normal = (face[1] - face[0]).cross(face[2] - face[0])
            if normal.dot(sum(face, Vector()) / len(face) - middle) < 0:
                face = face[::-1]
            self.c.face(face, mat)

    def block(self, at, size, mats, bevel=0.025, roll=0.0, yaw=0.0, pitch=0.0):
        """A chamfered box. `roll` tilts about the front axis, `yaw` about up."""
        half = [s / 2 for s in size]
        b = min(bevel, *[h * 0.8 for h in half])
        turn = (Matrix.Rotation(yaw, 3, "Z") @ Matrix.Rotation(-roll, 3, "Y")
                @ Matrix.Rotation(pitch, 3, "X"))
        centre = P(*at)

        def point(signs, axis):
            v = [signs[i] * (half[i] if i == axis else half[i] - b) for i in range(3)]
            return centre + turn @ P(*v)

        faces = []
        for axis in range(3):
            u, w = [i for i in range(3) if i != axis]
            for s in (-1, 1):
                loop = []
                for a, c in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    signs = [0, 0, 0]
                    signs[axis], signs[u], signs[w] = s, a, c
                    loop.append(point(signs, axis))
                faces.append(loop)
        for axis in range(3):
            u, w = [i for i in range(3) if i != axis]
            for a in (-1, 1):
                for c in (-1, 1):
                    ends = []
                    for s in (-1, 1):
                        signs = [0, 0, 0]
                        signs[axis], signs[u], signs[w] = s, a, c
                        ends.append(signs)
                    faces.append([point(ends[0], u), point(ends[1], u),
                                  point(ends[1], w), point(ends[0], w)])
        for x in (-1, 1):
            for y in (-1, 1):
                for z in (-1, 1):
                    faces.append([point((x, y, z), i) for i in range(3)])
        self.solid(faces, self.pick(mats))

    def rod(self, a, b, radius, mats, sides=7, end=None):
        mat = self.pick(mats)
        limb(self.c, [P(*a), P(*b)], [radius, radius if end is None else end], mat, sides, cap=mat)

    def path(self, points, radii, mats, sides=7):
        mat = self.pick(mats)
        limb(self.c, [P(*p) for p in points], radii, mat, sides, cap=mat)

    def blob(self, at, radii, mats, level=2, lumps=0.12):
        x, y, z = radii
        ball(self.c, P(*at), (x, z, y), mats if isinstance(mats, list) else [mats],
             self.rng, level, lumps)

    def lathe(self, at, rings, mats, sides=14, yaw=0.0):
        """Stacked (height, radius) rings; each band may take its own paint."""
        x, y, z = at
        loops = [[P(x + math.cos(a) * r, y + h, z + math.sin(a) * r)
                  for a in (yaw + math.tau * i / sides for i in range(sides))] for h, r in rings]
        for band, (low, high) in enumerate(zip(loops, loops[1:])):
            mat = mats[band % len(mats)] if isinstance(mats, list) else mats
            for i in range(sides):
                j = (i + 1) % sides
                self.c.face([low[i], high[i], high[j], low[j]], mat)
        last = mats[(len(loops) - 2) % len(mats)] if isinstance(mats, list) else mats
        self.c.face(loops[-1][::-1], last)
        self.c.face(loops[0], last)

    def log(self, a, b, radius, split=None, sides=14):
        """A sawn log from `a` to `b` in furrowed bark, with growth rings on both ends.
        `split` is (start, sweep) radians for a cleft piece, raw wood on its split faces."""
        bark = [material("Log bark " + c, c, 0.95) for c in ("5B3A28", "6E4A32", "4A2E21")]
        wood = [material("Log wood " + c, c, 0.85) for c in ("E2BE86", "B98652", "D9AF74", "8C5C38")]
        a, b = P(*a), P(*b)
        along = (b - a).normalized()
        side = along.orthogonal().normalized()
        up = along.cross(side)
        start, sweep = split or (0.0, math.tau)
        count = sides if split is None else max(3, round(sides * sweep / math.tau)) + 1
        step = sweep / (count if split is None else count - 1)
        outline = []
        for i in range(count):
            angle = start + step * i
            r = radius * (1 + self.rng.uniform(-0.04, 0.04) - (0.09 if i % 3 == 1 else 0))
            outline.append(side * math.cos(angle) * r + up * math.sin(angle) * r)
        if split is not None:
            outline.append(Vector())
        middle = sum(outline, Vector()) / len(outline)
        n = len(outline)

        def facing(face, out, mat):
            if (face[1] - face[0]).cross(face[2] - face[0]).dot(out) < 0:
                face = face[::-1]
            self.c.face(face, mat)

        for i in range(n):
            j = (i + 1) % n
            cleft = split is not None and (i >= count - 1)
            mat = wood[2 if i % 2 else 0] if cleft else bark[i % 3]
            face = [a + outline[i], a + outline[j], b + outline[j], b + outline[i]]
            facing(face, (outline[i] + outline[j]) / 2 - middle, mat)
        for end, out in ((a, -along), (b, along)):
            # The bark's rim, pale sapwood, two growth rings and the heart.
            scales = (1.0, 0.84, 0.6, 0.52, 0.28, 0.14)
            tones = (bark[2], wood[0], wood[1], wood[2], wood[1], wood[3])
            loops = [[end + middle + (v - middle) * s for v in outline] for s in scales]
            for ring, (outer, inner) in enumerate(zip(loops, loops[1:])):
                for i in range(n):
                    j = (i + 1) % n
                    facing([outer[i], outer[j], inner[j], inner[i]], out, tones[ring])
            facing(loops[-1], out, tones[-1])
            # A drying crack out from the heart.
            tip = outline[self.rng.randrange(n)]
            across = along.cross(tip - middle).normalized() * radius * 0.04
            lift = out * 0.002
            facing([end + middle + across + lift, end + middle - across + lift,
                    end + middle + (tip - middle) * 0.8 + lift], out, wood[3])

    # Parts shared between buildings.

    def footing(self, x0, x1, z0, z1, height=0.3):
        """Rounded river stones round the foot of the walls."""
        runs = [((x0, z1), (x1, z1)), ((x0, z0), (x1, z0)), ((x0, z0), (x0, z1)),
                ((x1, z0), (x1, z1))]
        for (ax, az), (bx, bz) in runs:
            length = math.hypot(bx - ax, bz - az)
            count = max(2, round(length / 0.34))
            yaw = 0.0 if az == bz else math.pi / 2
            for i in range(count):
                t = (i + 0.5) / count
                tall = height * self.rng.uniform(0.75, 1.1)
                self.block((ax + (bx - ax) * t, tall / 2, az + (bz - az) * t),
                           (length / count * 0.98, tall, self.rng.uniform(0.17, 0.23)),
                           self.stone, 0.07, yaw=yaw)

    def gable_roof(self, cx, eave, ridge, half, z0, z1, mats, rows=7, shingle=0.27):
        """Two slopes of fat overlapping shingles, a ridge and carved barge boards."""
        rise, length = ridge - eave, math.hypot(half, ridge - eave)
        angle = math.atan2(rise, half)
        for side in (-1, 1):
            # A dark deck under the shingles keeps gaps from showing sky.
            self.block((cx + side * half / 2, (eave + ridge) / 2 - 0.05, (z0 + z1) / 2),
                       (length, 0.08, z1 - z0 - 0.06), self.timber[1], 0.01, roll=-side * angle)
            for row in range(rows):
                t = (row + 0.5) / rows
                x, y = cx + side * half * (1 - t), eave + rise * t
                count = max(1, round((z1 - z0) / shingle))
                wide = (z1 - z0) / count
                offset = wide / 2 if row % 2 else 0.0
                for i in range(count + (row % 2)):
                    lo, hi = max(z0, z0 + i * wide - offset), min(z1, z0 + (i + 1) * wide - offset)
                    if hi - lo < 0.04:
                        continue
                    self.block((x, y + 0.035, (lo + hi) / 2),
                               (length / rows * 1.28, 0.075 * self.rng.uniform(0.85, 1.2),
                                (hi - lo) * 0.95), mats, 0.028, roll=-side * (angle - 0.07))
            for z in (z0, z1):
                self.block((cx + side * half / 2, (eave + ridge) / 2 - 0.02, z),
                           (length + 0.08, 0.14, 0.11), self.timber, 0.035, roll=-side * angle)
        for i in range(round((z1 - z0) / 0.3)):
            self.rod((cx, ridge + 0.08, z0 + i * 0.3), (cx, ridge + 0.08, z0 + (i + 1) * 0.3 - 0.02),
                     0.11, mats, 8, 0.095)
        self.blob((cx, ridge + 0.2, z1), (0.09, 0.09, 0.09), self.brass)

    def gable_wall(self, cx, half, base, ridge, z, mats, depth=0.12):
        front = [P(cx - half, base, z + depth / 2), P(cx + half, base, z + depth / 2),
                 P(cx, ridge, z + depth / 2)]
        back = [v - P(0, 0, depth) for v in front]
        faces = [front, back] + [[front[i], front[(i + 1) % 3], back[(i + 1) % 3], back[i]]
                                 for i in range(3)]
        self.solid(faces, self.pick(mats))

    def door(self, x, z, width, height, paint, sill=0.3):
        """An arched plank door in a ring of stones; `height` is to the crown."""
        r = width / 2
        spring = sill + height - r
        count = 5
        for i in range(count):
            u = -r + (i + 0.5) * width / count
            top = spring + math.sqrt(max(0.0, r * r - u * u))
            self.block((x + u, (sill + top) / 2, z), (width / count * 0.93, top - sill, 0.09),
                       paint, 0.02)
        for i in range(4):
            y = sill + (i + 0.5) * (spring - sill) / 4
            for side in (-1, 1):
                self.block((x + side * (r + 0.09), y, z + 0.02),
                           (0.18, (spring - sill) / 4 * 0.94, 0.17), self.stone, 0.04)
        for i in range(7):
            a = math.pi * (i + 0.5) / 7
            self.block((x + (r + 0.09) * math.cos(a), spring + (r + 0.09) * math.sin(a), z + 0.02),
                       (0.18, math.pi * (r + 0.09) / 7 * 0.96, 0.17), self.stone, 0.04, roll=a)
        for y in (sill + 0.3, spring - 0.1):
            self.block((x - r * 0.3, y, z + 0.06), (width * 0.6, 0.07, 0.03), self.iron, 0.008)
        self.blob((x + r * 0.55, sill + 0.85, z + 0.08), (0.055, 0.055, 0.04), self.brass)
        self.block((x, sill - 0.04, z + 0.06), (width + 0.36, 0.09, 0.2), self.stone, 0.03)

    def window(self, x, y, z, width, height, shutters=True, box=True, yaw_side=False):
        def at(u, v, w):
            return (x + w, y + v, z - u) if yaw_side else (x + u, y + v, z + w)

        yaw = math.pi / 2 if yaw_side else 0.0
        self.block(at(0, 0, 0), (width, height, 0.06), self.glass, 0.01, yaw=yaw)
        for u, v, w, h in ((0, height / 2 + 0.04, width + 0.18, 0.1),
                           (0, -height / 2 - 0.04, width + 0.22, 0.11),
                           (-width / 2 - 0.035, 0, 0.09, height), (width / 2 + 0.035, 0, 0.09, height),
                           (0, 0, 0.045, height), (0, 0, width, 0.045)):
            self.block(at(u, v, 0.045), (w, h, 0.07), self.cream, 0.018, yaw=yaw)
        if shutters:
            for side in (-1, 1):
                u = side * (width / 2 + 0.22)
                self.block(at(u, 0, 0.04), (0.23, height + 0.06, 0.06), self.teal[0], 0.02, yaw=yaw)
                for v in (-height / 4, height / 4):
                    self.block(at(u, v, 0.08), (0.2, 0.06, 0.03), self.teal[2], 0.01, yaw=yaw)
        if box:
            low = -height / 2 - 0.2
            self.block(at(0, low, 0.14), (width + 0.12, 0.17, 0.19), self.plank, 0.03, yaw=yaw)
            for i in range(round(width / 0.09)):
                u = -width / 2 + 0.05 + i * 0.09
                self.blob(at(u, low + 0.13, 0.15), (0.07, 0.065, 0.07), self.leaf, 1, 0.2)
                self.blob(at(u + 0.02, low + 0.2, 0.19), (0.038, 0.033, 0.038), self.bloom, 1)

    def pot(self, x, z, size=1.0, y=0.0):
        self.lathe((x, y, z), [(0, 0.09 * size), (0.18 * size, 0.135 * size),
                               (0.22 * size, 0.15 * size)], self.clay, 10)
        for _ in range(7):
            u, w = self.rng.uniform(-0.09, 0.09), self.rng.uniform(-0.09, 0.09)
            top = y + (0.26 + self.rng.uniform(0, 0.13)) * size
            self.blob((x + u * size, top, z + w * size), (0.085 * size,) * 3, self.leaf, 1, 0.25)
            if self.rng.random() > 0.4:
                self.blob((x + u * size, top + 0.08 * size, z + w * size),
                          (0.038 * size,) * 3, self.bloom, 1)

    def barrel(self, x, z, size=1.0, y=0.0):
        self.lathe((x, y, z), [(h * size, r * size) for h, r in
                               ((0, 0.19), (0.17, 0.24), (0.36, 0.24), (0.52, 0.19))],
                   self.plank, 12)
        for h in (0.08, 0.42):
            self.lathe((x, y + h * size, z), [(0, 0.228 * size), (0.045 * size, 0.232 * size)],
                       self.iron, 12)

    # Growth. Leaves are two folded triangles each, so a whole wall of them stays cheap.

    def leaf_at(self, at, out, size, mats):
        """A pointed leaf facing roughly `out`, hanging a little downward."""
        rng = self.rng
        out = Vector(out).normalized()
        tilt = Vector((rng.uniform(-1, 1), rng.uniform(-1, 0.4), rng.uniform(-1, 1)))
        down = (tilt - out * tilt.dot(out)).normalized()
        side = out.cross(down) * size * 0.55
        base = Vector(at)
        tip = base + down * size * 1.5
        waist = base + down * size * 0.65 + out * rng.uniform(-0.01, 0.025)
        mat = self.pick(mats)
        for edge in (side, -side):
            face = [base, waist + edge, tip]
            if (face[1] - face[0]).cross(face[2] - face[0]).dot(out) < 0:
                face = face[::-1]
            self.c.face([P(*v) for v in face], mat)

    def creeper(self, points, out, spread=0.14, bloom=None, thick=90, size=0.085):
        """A woody stem along `points` in a fall of leaves, `thick` of them to the metre."""
        rng = self.rng
        points = [Vector(p) for p in points]
        normal = Vector(out).normalized()
        for a, b in zip(points, points[1:]):
            self.rod(a, b, 0.016, self.timber, 4)
            across = (b - a).cross(normal).normalized()
            for i in range(round((b - a).length * thick)):
                at = (a.lerp(b, rng.random()) + across * rng.gauss(0, spread * 0.55)
                      + normal * rng.uniform(0.01, 0.075))
                self.leaf_at(at, normal + Vector((0, 0.5, 0)), size * rng.uniform(0.7, 1.25),
                             self.ivy)
                if bloom is not None and i % 9 == 4:
                    self.blob(at + normal * 0.045, (0.036,) * 3, self.bloom[bloom], 1)

    def swag(self, a, b, out, drops=5, bloom=None):
        """A vine run along an eave, sagging between its fixings, with loose ends hanging."""
        a, b = Vector(a), Vector(b)
        run = [a.lerp(b, i / 12) - Vector((0, 0.055 * abs(math.sin(i / 12 * math.pi * 3)), 0))
               for i in range(13)]
        self.creeper(run, out, 0.055, bloom, 80, 0.07)
        for i in range(drops):
            top = a.lerp(b, (i + self.rng.uniform(0.15, 0.85)) / drops)
            end = top - Vector((0, self.rng.uniform(0.14, 0.42), 0))
            self.creeper([top, end], out, 0.028, None, 55, 0.055)

    def verge(self, a, b, tufts=7):
        """Unmown grass and wildflowers where the wall meets the ground."""
        rng = self.rng
        for i in range(tufts):
            t = (i + rng.uniform(0.2, 0.8)) / tufts
            x, z = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
            tall = rng.uniform(0.13, 0.27)
            for blade in range(7):
                turn = blade * 0.9 + rng.uniform(-0.3, 0.3)
                lean = Vector((math.cos(turn), 0, math.sin(turn)))
                side = Vector((-lean.z, 0, lean.x)) * 0.022
                foot = Vector((x, 0, z)) + lean * 0.03
                tip = foot + lean * tall * 0.55 + Vector((0, tall * rng.uniform(0.7, 1.2), 0))
                self.c.face([P(*(foot - side)), P(*(foot + side)), P(*tip)], self.pick(self.leaf))
            if rng.random() > 0.55:
                self.blob((x, tall + 0.02, z), (0.033, 0.026, 0.033), self.bloom, 1)

    def lantern(self, x, y, z):
        self.rod((x, y + 0.2, z - 0.14), (x, y + 0.2, z + 0.04), 0.022, self.iron)
        self.block((x, y, z), (0.14, 0.18, 0.14), self.glass, 0.03)
        for dy in (-0.11, 0.11):
            self.block((x, y + dy, z), (0.18, 0.05, 0.18), self.iron, 0.015)


def farmhouse(k):
    door_x, front = -0.47, 1.2
    k.block((0, 1.15, 0), (3.6, 1.95, 2.3), k.plaster[0], 0.05)
    k.footing(-1.83, 1.83, -1.17, 1.17, 0.36)
    for x in (-1.8, 1.8):
        for z in (-1.15, 1.15):
            k.block((x, 1.18, z), (0.18, 1.95, 0.18), k.timber, 0.04)
    for z in (-1.17, 1.17):
        k.block((0, 2.16, z), (3.8, 0.17, 0.17), k.timber, 0.04)
    for z in (-1.1, 1.1):
        k.gable_wall(0, 1.82, 2.18, 3.19, z, k.plaster)
    # Cedar siding and a round loft light below the ridge.
    for i in range(7):
        k.block((0, 2.29 + 0.135 * i, 1.18), (3.29 - 0.46 * i, 0.14, 0.06),
                k.plank, 0.012, pitch=-0.15)
    for depth, radius, mat in [(1.22, 0.32, k.timber[1]), (1.25, 0.284, k.cream),
                               (1.28, 0.224, k.glass)]:
        k.rod((0, 2.69, depth - 0.04), (0, 2.69, depth), radius, mat, 24)
    for w, h in ((0.45, 0.035), (0.035, 0.45)):
        k.block((0, 2.69, 1.29), (w, h, 0.03), k.cream, 0.006)
    k.gable_roof(0, 2.02, 3.28, 2.13, -1.45, 1.48, k.tile, 7, 0.32)
    k.block((1.04, 2.94, -0.42), (0.44, 0.85, 0.38), k.stone[2], 0.02)
    for row in range(5):
        for side in (-0.13, 0.13):
            k.block((1.02 + side + row * 0.006, 2.55 + row * 0.17, -0.42), (0.25, 0.16, 0.46),
                    k.stone, 0.05)
    k.block((1.05, 3.39, -0.42), (0.68, 0.14, 0.6), k.stone[3], 0.04)
    for x in (0.93, 1.2):
        k.lathe((x, 3.45, -0.42), [(0, 0.09), (0.16, 0.075), (0.18, 0.105)], k.clay, 9)
    k.door(door_x, front, 0.82, 1.73, k.teal, 0.22)
    # A sheltered veranda, with a clear walk from the path to the door.
    k.block((0, 0.07, 1.44), (3.59, 0.14, 0.64), k.timber)
    for i in range(4):
        k.block((0, 0.17, 1.19 + i * 0.16), (3.68, 0.075, 0.156), k.plank, 0.012)
    k.block((door_x, 0.053, 1.88), (1.22, 0.106, 0.34), k.stone, 0.03)
    for x in (-1.68, 1.68):
        k.block((x, 1.06, 1.67), (0.105, 1.79, 0.105), k.timber)
        k.block((x, 0.34, 1.67), (0.16, 0.28, 0.16), k.teal[0])
        k.rod((x, 1.54, 1.67), (x * 0.8, 1.91, 1.67), 0.046, k.timber)
    k.block((0, 1.93, 1.67), (3.77, 0.115, 0.12), k.timber)
    k.block((0, 2.09, 1.51), (3.48, 0.06, 0.86), k.timber[1], pitch=0.38)
    for row in range(3):
        inset = 1 if row == 2 else 0
        for i in range(inset, 13 - inset):
            k.block(((i - 6) * 0.302, 2.05 + row * 0.114, 1.79 - row * 0.26),
                    (0.296, 0.065, 0.325), k.red, 0.012, pitch=0.33)
    k.block((0, 1.95, 1.93), (3.96, 0.095, 0.08), k.cream, 0.016)
    for x0, x1 in [(-1.68, -1.09), (0.15, 1.68)]:
        count = round((x1 - x0) / 0.16)
        for i in range(count + 1):
            x = x0 + (x1 - x0) * i / count
            k.block((x, 0.405, 1.69), (0.055, 0.4, 0.055), k.cream, 0.01)
        k.block(((x0+x1)/2, 0.62, 1.69), (x1-x0+0.08, 0.07, 0.105), k.teal[0])
    k.window(1.02, 1.28, front - 0.02, 0.6, 0.62)
    k.window(-1.38, 1.3, front - 0.02, 0.3, 0.55, shutters=False)
    k.window(1.82, 1.3, 0.1, 0.55, 0.55, yaw_side=True)
    k.lantern(0.26, 1.54, 1.34)
    k.pot(0.37, 1.91, 1.25)
    k.pot(-1.32, 1.91, 1.1)
    k.pot(-1.62, 1.86, 0.76)
    k.barrel(2.04, 0.62, 1.15)
    for row, count in enumerate((5, 4, 3)):
        for i in range(count):
            z = -0.75 + i * 0.17 + row * 0.085
            k.rod((1.82, 0.09 + row * 0.14, z), (2.2, 0.09 + row * 0.14, z), 0.085, k.timber)
            k.rod((2.2, 0.09 + row * 0.14, z), (2.215, 0.09 + row * 0.14, z), 0.062, k.plank[2])
    # Ivy up the left corner, roses up the right post and round the side.
    k.creeper([(-1.78, 0.25, 1.24), (-1.66, 0.95, 1.24), (-1.78, 1.55, 1.24),
               (-1.55, 2.12, 1.24)], (0, 0, 1), 0.17)
    k.creeper([(1.76, 0.2, 1.73), (1.62, 0.8, 1.74), (1.75, 1.35, 1.74), (1.66, 1.95, 1.8)],
              (0, 0, 1), 0.09, bloom=0)
    k.creeper([(1.83, 0.3, -0.95), (1.83, 1.2, -0.7), (1.83, 1.9, -0.95), (1.83, 2.05, -0.3),
               (1.83, 1.95, 0.55)], (1, 0, 0), 0.19, bloom=1)
    k.swag((-1.85, 1.91, 2.0), (-0.9, 1.91, 2.0), (0, 0, 1), 3)
    k.swag((0.45, 1.91, 2.0), (1.9, 1.91, 2.0), (0, 0, 1), 4, bloom=0)
    k.swag((2.16, 1.98, 1.4), (2.16, 1.98, -0.4), (1, 0, 0), 5)
    k.verge((-1.9, -1.25), (-1.9, 1.15), 8)
    k.verge((1.93, -1.15), (1.93, 0.2), 5)
    k.verge((-1.7, -1.27), (1.7, -1.27), 9)


def greenhouse(k):
    """A brick-footed glasshouse with a glazed lantern along its ridge; its door faces +z."""
    pane = material("Greenhouse glass", "BFE0D4", 0.15)
    pane.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.28
    pane.surface_render_method = "BLENDED"
    brick = [material(f"Brick {i}", c) for i, c in enumerate(("B0603F", "9E5236", "BD7049"))]
    hw, hd, sill, wall, ridge, door = 1.85, 1.35, 0.62, 2.3, 3.45, 0.5
    # The glazing bar all round lines up with the door's head.
    head = 1.68
    k.block((0, 0.04, 0), (hw * 2 + 0.1, 0.08, hd * 2 + 0.1), k.stone[2], 0.02)

    # Brick courses under the glass, broken at the doorway.
    def bricks(ax, az, bx, bz):
        length = math.hypot(bx - ax, bz - az)
        count = max(1, round(length / 0.3))
        yaw = 0.0 if az == bz else math.pi / 2
        for row in range(5):
            shift = 0.5 if row % 2 else 0.0
            for i in range(count + (row % 2)):
                lo, hi = max(0.0, (i - shift) / count), min(1.0, (i + 1 - shift) / count)
                if hi - lo < 0.02:
                    continue
                t = (lo + hi) / 2
                k.block((ax + (bx - ax) * t, 0.06 + row * 0.11, az + (bz - az) * t),
                        (length * (hi - lo) * 0.95, 0.1, 0.17), brick, 0.015, yaw=yaw)
        k.block(((ax + bx) / 2, sill, (az + bz) / 2), (length + 0.1, 0.09, 0.24), k.cream, 0.025,
                yaw=yaw)

    bricks(-hw, -hd, hw, -hd)
    bricks(-hw, -hd, -hw, hd)
    bricks(hw, -hd, hw, hd)
    bricks(-hw, hd, -door, hd)
    bricks(door, hd, hw, hd)

    # Glazing bars, a transom and the glass itself.
    high = wall - sill
    for z in (-hd, hd):
        side = (hw - door) / 3
        for x in ([-hw + i * hw / 3 for i in range(7)] if z < 0 else
                  [s * (door + i * side) for s in (-1, 1) for i in (1, 2)]):
            k.block((x, sill + high / 2, z), (0.07, high, 0.07), k.cream, 0.018)
        for a, b in ((-hw, hw),) if z < 0 else ((-hw, -door), (door, hw)):
            k.block(((a + b) / 2, sill + high / 2, z), (b - a, high, 0.02), pane, 0.005)
            k.block(((a + b) / 2, head, z), (b - a, 0.05, 0.06), k.cream, 0.012)
        k.gable_wall(0, hw, wall, ridge - 0.05, z, pane, 0.02)
        for side in (-1, 1):
            lean = math.atan2(ridge - wall, hw)
            k.block((side * hw / 2, (wall + ridge) / 2, z), (math.hypot(hw, ridge - wall), 0.12, 0.13),
                    k.teal, 0.03, roll=-side * lean)
        # A sunburst of bars in the gable.
        for turn in (-1.15, -0.6, 0.0, 0.6, 1.15):
            reach = 0.92 / (math.cos(turn) * 0.92 / (ridge - wall - 0.1) + abs(math.sin(turn)) * 0.92 / (hw - 0.1))
            k.rod((0, wall, z), (math.sin(turn) * reach, wall + math.cos(turn) * reach, z), 0.022,
                  k.cream, 6)
        k.block((0, wall, z), (hw * 2 + 0.12, 0.13, 0.14), k.teal, 0.03)
    for x in (-hw, hw):
        for i in range(5):
            z = -hd + i * hd / 2
            k.block((x, sill + high / 2, z), (0.07, high, 0.07), k.cream, 0.018)
        k.block((x, sill + high / 2, 0), (0.02, high, hd * 2), pane, 0.005)
        k.block((x, head, 0), (0.06, 0.05, hd * 2), k.cream, 0.012)
        k.block((x, wall, 0), (0.14, 0.13, hd * 2 + 0.12), k.teal, 0.03)
    for x in (-hw, hw):
        for z in (-hd, hd):
            k.block((x, wall / 2 + 0.04, z), (0.15, wall, 0.15), k.teal, 0.035)

    lean = math.atan2(ridge - wall, hw)
    run = math.hypot(hw, ridge - wall)
    # The lantern: half its width, half its length, and where it meets the slopes.
    vent, long = 0.4, hd - 0.14
    curb = ridge - vent * (ridge - wall) / hw
    for side in (-1, 1):
        k.block((side * hw / 2, (wall + ridge) / 2 + 0.02, 0), (run, 0.02, hd * 2), pane, 0.005,
                roll=-side * lean)
        for i in range(7):
            z = -hd + 0.2 + i * (hd * 2 - 0.4) / 6
            k.block((side * (hw + vent) / 2, (wall + curb) / 2 + 0.045, z),
                    (run * (1 - vent / hw), 0.05, 0.045), k.cream, 0.012, roll=-side * lean)
    # It runs almost the whole ridge, glazed and pitched like the roof below.
    eave, over = curb + 0.32, vent + 0.1
    top = eave + vent * (ridge - wall) / hw
    slope = math.hypot(over, over * (ridge - wall) / hw)
    middle = top - over * (ridge - wall) / hw / 2
    for side in (-1, 1):
        x = side * vent
        k.block((x, curb + 0.05, 0), (0.1, 0.12, long * 2 + 0.1), k.teal, 0.025)
        k.block((x, (curb + eave) / 2 + 0.04, 0), (0.02, eave - curb, long * 2), pane, 0.005)
        k.block((x, eave, 0), (0.08, 0.07, long * 2 + 0.08), k.teal, 0.02)
        for i in range(7):
            z = -long + i * long / 3
            k.block((x, (curb + eave) / 2 + 0.04, z), (0.055, eave - curb, 0.055), k.cream, 0.012)
        k.block((side * over / 2, middle + 0.04, 0), (slope, 0.02, long * 2 + 0.16), pane, 0.005,
                roll=-side * lean)
        for i in range(1, 6):
            k.block((side * over / 2, middle + 0.065, -long + i * long / 3), (slope, 0.045, 0.045),
                    k.cream, 0.012, roll=-side * lean)
        for z in (-long - 0.08, long + 0.08):
            k.block((side * over / 2, middle + 0.05, z), (slope + 0.05, 0.1, 0.1), k.teal, 0.025,
                    roll=-side * lean)
    for z in (-long, long):
        k.gable_wall(0, vent, eave, top, z, pane, 0.02)
        k.block((0, (curb + eave) / 2 + 0.04, z), (vent * 2, eave - curb, 0.02), pane, 0.005)
        k.block((0, eave, z), (vent * 2, 0.07, 0.07), k.teal, 0.02)
    k.block((0, top + 0.07, 0), (0.15, 0.1, long * 2 + 0.26), k.teal, 0.03)
    k.block((0, ridge + 0.03, 0), (0.15, 0.12, hd * 2 + 0.14), k.teal, 0.03)
    for z in (-long - 0.06, long + 0.06):
        k.rod((0, top + 0.1, z), (0, top + 0.24, z), 0.022, k.iron)
        k.blob((0, top + 0.28, z), (0.06, 0.075, 0.06), k.brass)

    # Double doors at the farmer's scale, with a fixed light over them and a stone step.
    front = hd + 0.02
    for x in (-door, door):
        k.block((x, wall / 2, front), (0.1, wall, 0.12), k.teal, 0.022)
    k.block((0, head, front), (door * 2 + 0.1, 0.1, 0.13), k.teal, 0.022)
    k.block((0, (head + wall) / 2, hd), (door * 2 - 0.1, wall - head, 0.02), pane, 0.005)
    k.block((0, (head + wall) / 2, front), (0.05, wall - head, 0.05), k.cream, 0.012)
    foot, crown, leaf = 0.12, head - 0.06, door - 0.06
    for side in (-1, 1):
        x = side * (leaf / 2 + 0.008)
        for u in (-1, 1):
            k.block((x + u * (leaf / 2 - 0.035), (foot + crown) / 2, front), (0.07, crown - foot, 0.07),
                    k.teal[2], 0.015)
        for y, tall in ((foot + 0.05, 0.1), (sill, 0.09), (crown - 0.04, 0.08)):
            k.block((x, y, front), (leaf - 0.1, tall, 0.065), k.teal[2], 0.015)
        k.block((x, (foot + sill) / 2 + 0.02, hd + 0.01), (leaf - 0.1, sill - foot - 0.1, 0.04),
                k.teal[1], 0.012)
        k.block((x, (sill + crown) / 2, hd), (leaf - 0.1, crown - sill, 0.02), pane, 0.005)
        k.block((x, (sill + crown) / 2, front), (leaf - 0.1, 0.035, 0.04), k.cream, 0.008)
        k.rod((side * 0.045, 0.78, hd + 0.09), (side * 0.045, 1.0, hd + 0.09), 0.02, k.brass)
    k.block((0, (foot + crown) / 2, front + 0.03), (0.045, crown - foot, 0.03), k.teal[1], 0.01)
    k.block((0, 0.05, hd + 0.3), (door * 2 + 0.36, 0.11, 0.4), k.stone, 0.04)

    # Staging with seedlings, vines heavy with fruit, and a little lemon tree.
    fruit = material("Ripe tomato", "D2452F", 0.45)
    lemon = material("Lemon", "EBC23C", 0.5)
    for x in (-1.38, 1.38):
        k.block((x, 0.78, -0.05), (0.62, 0.09, 2.3), k.plank, 0.02)
        for z in (-1.05, 0.0, 0.95):
            k.block((x, 0.4, z), (0.5, 0.7, 0.07), k.timber, 0.02)
        for i in range(6):
            k.pot(x, -1.0 + i * 0.38, 0.72, 0.82)
    for x in (-0.75, -0.15, 0.45):
        k.lathe((x, 0.08, -0.95), [(0, 0.15), (0.26, 0.19)], k.clay, 10)
        k.rod((x, 0.3, -0.95), (x, 1.6, -0.95), 0.015, k.timber)
        for i in range(14):
            y = 0.4 + i * 0.09
            u, w = k.rng.uniform(-0.15, 0.15), k.rng.uniform(-0.12, 0.12)
            k.blob((x + u, y, -0.95 + w), (0.13, 0.11, 0.11), k.leaf, 1, 0.3)
            if i % 3 == 1:
                k.blob((x - u, y - 0.04, -0.83 + w), (0.055, 0.055, 0.055), fruit, 1)
    k.lathe((0.95, 0.08, -0.75), [(0, 0.2), (0.36, 0.27)], k.clay, 12)
    k.rod((0.95, 0.4, -0.75), (0.95, 1.25, -0.75), 0.045, k.timber)
    for _ in range(26):
        u, v, w = (k.rng.uniform(-1, 1) for _ in range(3))
        k.blob((0.95 + u * 0.3, 1.5 + v * 0.28, -0.75 + w * 0.28), (0.17, 0.15, 0.17), k.leaf, 1, 0.3)
    for i in range(7):
        a = i * 0.9
        k.blob((0.95 + math.cos(a) * 0.38, 1.35 + (i % 3) * 0.14, -0.75 + math.sin(a) * 0.36),
               (0.06, 0.07, 0.06), lemon, 1)

    # A rain barrel by the corner, and spare pots by the door.
    k.barrel(hw + 0.3, 0.7, 1.3)
    k.path([(hw + 0.08, wall, 0.7), (hw + 0.3, wall - 0.2, 0.7), (hw + 0.3, 0.7, 0.7)],
           [0.035, 0.035, 0.035], k.iron)
    k.pot(-1.2, hd + 0.3, 1.25)
    k.pot(-1.62, hd + 0.24, 0.85)
    k.pot(1.25, hd + 0.3, 1.0)

    # A grapevine up the front corner and along the gutter, clear of the panes' middle.
    k.creeper([(-hw - 0.05, 0.1, hd + 0.09), (-hw + 0.05, 1.2, hd + 0.09),
               (-hw, wall, hd + 0.1)], (0, 0, 1), 0.12)
    k.swag((-hw, wall + 0.02, hd + 0.12), (-0.55, wall + 0.02, hd + 0.12), (0, 0, 1), 3)
    k.creeper([(hw + 0.1, 0.1, -hd + 0.1), (hw + 0.1, 1.1, -hd + 0.25),
               (hw + 0.1, wall, -hd + 0.05)], (1, 0, 0), 0.14, bloom=1)
    k.swag((hw + 0.1, wall, -hd), (hw + 0.1, wall, 0.1), (1, 0, 0), 3)
    k.verge((-hw - 0.12, -hd), (-hw - 0.12, hd), 8)
    k.verge((hw + 0.12, -hd), (hw + 0.12, 0.2), 6)


def water_tower(k):
    water = material("Spout water", "7FB8C8", 0.3)
    for x in (-1, 1):
        for z in (-1, 1):
            k.path([(x * 0.82, 0, z * 0.82), (x * 0.56, 2.0, z * 0.56)], [0.18, 0.15], k.timber, 7)
            k.blob((x * 0.82, 0.07, z * 0.82), (0.29, 0.14, 0.29), k.stone)
    for a, b in (((-1, 1), (1, 1)), ((1, 1), (1, -1)), ((1, -1), (-1, -1)), ((-1, -1), (-1, 1))):
        for low, high in ((a, b), (b, a)):
            k.rod((low[0] * 0.78, 0.35, low[1] * 0.78), (high[0] * 0.6, 1.72, high[1] * 0.6),
                  0.07, k.timber)
    for side in (-0.64, 0.64):
        k.block((side, 1.9, 0), (0.2, 0.2, 1.7), k.timber, 0.045)
        k.block((0, 1.9, side), (1.7, 0.2, 0.2), k.timber, 0.045)
    k.block((0, 2.04, 0), (1.82, 0.16, 1.82), k.plank, 0.035)
    staves = 16
    for i in range(staves):
        a = math.tau * i / staves
        k.block((math.cos(a) * 0.72, 2.66, math.sin(a) * 0.72), (0.1, 1.15, 0.29), k.plank,
                0.035, yaw=-a)
    k.lathe((0, 2.1, 0), [(0, 0.68), (1.05, 0.68)], k.timber[1], staves)
    for h in (2.3, 3.0):
        k.lathe((0, h, 0), [(0, 0.79), (0.07, 0.79)], k.iron, 24)
    for row in range(6):
        r, y = 0.98 - row * 0.155, 3.22 + row * 0.15
        k.lathe((0, y, 0), [(0, r), (0.07, r - 0.02), (0.2, max(0.02, r - 0.19))],
                [k.red[row % 3], k.red[(row + 1) % 3]], 14, row * 0.22)
    k.rod((0, 4.1, 0), (0, 4.42, 0), 0.025, k.iron)
    k.blob((0, 4.46, 0), (0.08, 0.08, 0.08), k.brass)
    for side in (-0.2, 0.2):
        k.rod((side, 0, 1.15), (side, 2.95, 0.8), 0.035, k.timber)
    for i in range(10):
        t = (i + 0.6) / 10.5
        k.rod((-0.2, 2.95 * t, 1.15 - 0.35 * t), (0.2, 2.95 * t, 1.15 - 0.35 * t), 0.025, k.plank)
    k.path([(0.66, 2.25, 0), (1.05, 2.22, 0), (1.1, 1.9, 0)], [0.07, 0.07, 0.07], k.iron)
    k.lathe((1.1, 0, 0), [(0, 0.3), (0.42, 0.36)], k.plank, 14)
    k.lathe((1.1, 0.36, 0), [(0, 0.33), (0.07, 0.33)], water, 14)
    k.barrel(-1.05, 0.55)
    # Bindweed winding up two of the legs.
    for x, bloom in ((-1, 1), (1, None)):
        k.creeper([(x * 0.86, 0.15, 0.9), (x * 0.67, 0.75, 0.84), (x * 0.72, 1.35, 0.7),
                   (x * 0.6, 1.95, 0.68)], (0, 0, 1), 0.075, bloom)
    k.verge((-0.9, -0.95), (0.9, -0.95), 6)


def lighthouse(k):
    shell, oxide = material("Limewash", "F4E6C6"), material("Harbour red", "BE4632")
    blue = material("Harbour blue", "2C4E58")
    lamp = glow("Beacon lamp", "FFD36A", 2.2)
    for i in range(34):
        a = math.tau * i / 34
        k.blob((math.cos(a) * 2.34, 0.3, math.sin(a) * 2.34), (0.34, 0.38, 0.34), k.stone, 2, 0.18)
    k.lathe((0, 0, 0), [(0, 2.45), (0.55, 2.3)], k.stone[0], 28)
    foot, height, base, top = 0.55, 11.6, 2.12, 1.38

    def radius(y):
        return base - (base - top) * (y - foot) / height

    for i in range(6):
        h0, h1 = foot + height / 6 * i, foot + height / 6 * (i + 1)
        k.lathe((0, 0, 0), [(h0, radius(h0)), (h1, radius(h1))], oxide if i % 2 else shell, 28)
        k.lathe((0, 0, 0), [(h1 - 0.1, radius(h1) + 0.07), (h1 + 0.06, radius(h1) + 0.06)],
                k.cream, 28)
    # The door stands in a stone porch with a little roof and steps up to it.
    k.block((0, 1.7, 1.93), (1.9, 2.4, 0.5), k.stone, 0.08)
    k.door(0, 2.2, 1.05, 2.05, k.teal, 0.55)
    k.gable_roof(0, 2.85, 3.5, 1.2, 1.7, 2.75, k.red, 4, 0.27)
    for row in range(3):
        k.block((0, 0.45 - row * 0.18, 2.42 + row * 0.3), (1.6 + row * 0.25, 0.18, 0.4),
                k.stone, 0.05)
    for side in (-1, 1):
        k.lantern(side * 0.95, 2.0, 2.3)
        k.pot(side * 1.35, 2.45, 1.4)
    for y in (4.6, 7.4, 10.2):
        k.window(0, y, radius(y) - 0.02, 0.55, 0.8, shutters=False, box=y < 5)
    for y in (3.4, 8.8):
        for side in (-1, 1):
            r = side * (radius(y) - 0.02)
            k.window(0, y, r, 0.45, 0.65, shutters=False, box=False, yaw_side=True)
    deck = foot + height
    k.lathe((0, deck - 0.2, 0), [(0, 1.45), (0.5, 2.3), (0.82, 2.3)], blue, 28)
    for i in range(24):
        a = math.tau * i / 24
        x, z = math.cos(a) * 2.14, math.sin(a) * 2.14
        k.rod((x, deck + 0.6, z), (x, deck + 1.55, z), 0.05, k.iron)
    k.lathe((0, deck + 1.52, 0), [(0, 2.22), (0.12, 2.22), (0.12, 2.04)], k.iron, 32)
    k.lathe((0, deck + 0.62, 0), [(0, 1.2), (2.2, 1.2)], lamp, 10)
    for i in range(10):
        a = math.tau * (i + 0.5) / 10
        x, z = math.cos(a) * 1.25, math.sin(a) * 1.25
        k.rod((x, deck + 0.62, z), (x, deck + 2.82, z), 0.08, k.iron)
    k.lathe((0, deck + 2.78, 0), [(0, 1.75), (0.22, 1.7), (0.8, 1.15), (1.3, 0.38), (1.5, 0.16)],
            oxide, 28)
    k.blob((0, deck + 4.55, 0), (0.3, 0.36, 0.3), k.brass)
    k.rod((0, deck + 4.8, 0), (0, deck + 5.35, 0), 0.05, k.iron)
    k.barrel(-2.55, 1.2, 1.5)
    k.barrel(-2.75, 0.45, 1.2)
    k.block((2.6, 0.32, 1.2), (0.62, 0.62, 0.62), k.plank, 0.05, yaw=0.4)
    k.block((2.5, 0.82, 1.2), (0.45, 0.4, 0.45), k.plank, 0.05, yaw=-0.2)


def terrace(k, steps=3, rice_grows=True):
    bamboo = [material(f"Bamboo {i}", c) for i, c in enumerate(("C9974E", "B8853F", "D6A95F"))]
    thatch = [material(f"Thatch {i}", c) for i, c in enumerate(("B68A45", "A2783A", "C69C55", "8F6A33"))]
    turf = [material(f"Terrace turf {i}", c) for i, c in enumerate(("7F9E3E", "92AE48"))]
    if not rice_grows:
        # Tilled, so an empty step is not mistaken for the lawn and plants stand out.
        turf = [material(f"Terrace soil {i}", c) for i, c in enumerate(("7A5034", "8A5E3D"))]
    rice = [material(f"Rice {i}", c) for i, c in enumerate(("A6BF4B", "BFCB55", "8DAE43"))]
    for step in range(steps):
        height, z, width = 0.24 * (step + 1), -1.35 - step * 0.97, 5.4 - step * 0.45
        k.block((0, height / 2, z), (width - 0.14, height, 0.9), turf, 0.08)
        count = round(width / 0.33)
        for course in range(step + 1):
            for i in range(count):
                k.block((-width / 2 + (i + 0.5) * width / count, 0.12 + course * 0.23, z + 0.47),
                        (width / count * 0.95, 0.23, 0.2), k.stone, 0.085)
        for i in range(round(width / 0.17) if rice_grows else 0):
            for row in (-0.22, 0.14):
                x = -width / 2 + 0.14 + i * 0.165
                k.blob((x, height + 0.09, z + row + k.rng.uniform(-0.05, 0.05)),
                       (0.05, 0.13, 0.05), rice, 1, 0.3)
    for x in (-0.98, 0.98):
        for z in (-0.68, 0.68):
            k.block((x, 1.03, z), (0.24, 2.06, 0.24), k.timber, 0.05)
            brace(k, x, 1.9, z, True, -1 if x > 0 else 1, 0.36)
    for z in (-0.68, 0.68):
        k.block((0, 1.98, z), (2.34, 0.19, 0.2), k.timber, 0.045)
    for i in range(10):
        k.rod((-0.99 + i * 0.22, 0.52, -0.82), (-0.99 + i * 0.22, 0.52, 0.82), 0.1, bamboo, 8)
    k.gable_roof(0, 1.95, 2.95, 1.55, -1.12, 1.12, thatch, 7, 0.15)
    for i in range(4):
        k.block((0, 0.08 + i * 0.13, 1.42 - i * 0.18), (1.1, 0.1, 0.24), bamboo, 0.035)
    k.block((0, 0.82, -0.3), (1.15, 0.42, 0.62), k.plank, 0.05)
    k.block((0, 1.08, -0.3), (1.24, 0.15, 0.7), k.timber, 0.06)
    for x in (-0.36, 0.36):
        k.block((x, 0.9, 0.03), (0.09, 0.5, 0.05), k.iron, 0.01)
    k.blob((0, 0.93, 0.05), (0.07, 0.08, 0.04), k.brass)
    k.pot(-0.72, 0.42, 0.9, 0.6)
    k.barrel(1.4, 0.3, 0.9)
    k.lantern(0.82, 1.6, 0.8)


def coop_wood(k):
    """A henhouse on legs in a fenced run; the gate and the hen door face +z."""
    x, z = -0.5, -0.4
    for dx in (-0.62, 0.62):
        for dz in (-0.42, 0.42):
            k.block((x + dx, 0.22, z + dz), (0.14, 0.44, 0.14), k.timber, 0.04)
    k.block((x, 0.45, z), (1.56, 0.1, 1.12), k.timber, 0.03)
    k.block((x, 0.9, z), (1.38, 0.82, 0.94), k.plank[0], 0.04)
    for i in range(9):
        u = x - 0.6 + i * 0.15
        for dz in (-0.485, 0.485):
            k.block((u, 0.9, z + dz), (0.14, 0.8, 0.05), k.plank, 0.022)
    for dx in (-0.7, 0.7):
        for dz in (-0.48, 0.48):
            k.block((x + dx, 0.91, z + dz), (0.11, 0.86, 0.11), k.cream, 0.03)
    # The hen door and its ramp.
    door = x + 0.24
    k.block((door, 0.72, z + 0.52), (0.34, 0.42, 0.03), k.timber[1], 0.01)
    k.rod((door, 0.93, z + 0.51), (door, 0.93, z + 0.54), 0.17, k.timber[1], 14)
    for side in (-1, 1):
        k.block((door + side * 0.2, 0.75, z + 0.53), (0.07, 0.5, 0.06), k.cream, 0.02)
    k.block((door, 0.26, z + 0.86), (0.4, 0.05, 0.82), k.plank[1], 0.012, pitch=0.52)
    for i in range(5):
        t = i / 5
        k.block((door, 0.09 + t * 0.42, z + 1.19 - t * 0.66), (0.4, 0.035, 0.06), k.timber, 0.01)
    # The picket run, open at the gate.
    low_x, high_x, back, front = -1.38, 1.38, -0.95, 0.95
    runs = [((low_x, front), (0.12, front)), ((0.78, front), (high_x, front)),
            ((high_x, front), (high_x, back)), ((high_x, back), (low_x, back)),
            ((low_x, back), (low_x, front))]
    for (ax, az), (bx, bz) in runs:
        count = max(2, round(math.hypot(bx - ax, bz - az) / 0.21))
        for i in range(count + 1):
            t = i / count
            px, pz = ax + (bx - ax) * t, az + (bz - az) * t
            k.block((px, 0.23, pz), (0.07, 0.46, 0.07), k.cream, 0.02)
        for h in (0.16, 0.34):
            k.rod((ax, h, az), (bx, h, bz), 0.028, k.timber)
    for gx in (0.12, 0.78):
        k.block((gx, 0.32, front), (0.13, 0.64, 0.13), k.timber, 0.04)
        k.blob((gx, 0.68, front), (0.08, 0.08, 0.08), k.brass)
    # The gate stands open.
    for i in range(4):
        k.block((0.83 + i * 0.03, 0.23, front + 0.08 + i * 0.15), (0.06, 0.4, 0.07), k.cream, 0.02)
    for h in (0.14, 0.34):
        k.rod((0.8, h, front + 0.04), (0.93, h, front + 0.56), 0.025, k.timber)
    straw = material("Straw", "DDB95C")
    for i in range(110):
        u, w = k.rng.uniform(low_x + 0.15, high_x - 0.15), k.rng.uniform(back + 0.15, front - 0.1)
        k.rod((u, 0.012, w), (u + k.rng.uniform(-0.13, 0.13), 0.035, w + k.rng.uniform(-0.13, 0.13)),
              0.011, straw, 3)


    k.verge((low_x - 0.08, back), (low_x - 0.08, front), 6)
    k.verge((low_x, back - 0.08), (high_x, back - 0.08), 8)
    k.creeper([(x - 0.66, 0.5, z + 0.56), (x - 0.62, 0.95, z + 0.56), (x - 0.3, 1.32, z + 0.56)],
              (0, 0, 1), 0.07, bloom=3)


def coop_trim(k):
    x, z = -0.5, -0.4
    for dz in (-0.45, 0.45):
        k.gable_wall(x, 0.72, 1.3, 1.86, z + dz, k.plank)
    k.gable_roof(x, 1.28, 1.94, 0.98, z - 0.68, z + 0.68, k.red, 6, 0.21)
    k.window(x - 0.34, 0.98, z + 0.53, 0.24, 0.24, shutters=False, box=False)
    k.blob((x, 1.5, z + 0.53), (0.11, 0.11, 0.04), k.cream)
    # The nest box hangs off the side, with its own little lid.
    k.block((x - 0.84, 0.82, z), (0.3, 0.36, 0.62), k.plank, 0.035)
    k.block((x - 0.88, 1.05, z), (0.44, 0.07, 0.72), k.teal, 0.025, roll=0.28)
    # Feed trough, water pan and a sack of grain in the run.
    k.block((0.86, 0.08, -0.55), (0.72, 0.12, 0.22), k.plank[1], 0.03)
    for i in range(14):
        k.blob((0.56 + i * 0.045, 0.16, -0.55 + k.rng.uniform(-0.05, 0.05)), (0.035, 0.025, 0.035),
               material("Grain feed", "E2B04A"), 1)
    k.lathe((1.05, 0.0, 0.3), [(0, 0.17), (0.09, 0.2)], k.clay, 12)
    k.lathe((1.05, 0.07, 0.3), [(0, 0.15), (0.025, 0.15)], material("Water pan", "4E93A8", 0.25), 12)
    k.blob((0.62, 0.2, -0.72), (0.17, 0.22, 0.15), k.cream, 2, 0.1)


def pier(k):
    """Lantern Harbour, about the walkway at DOCK: +x is out to sea. The boat berths between two
    jetties; the harbour master, a warehouse and a fish market stand on the bank behind."""
    pile = material("Wet timber", "4E3626")
    rope = material("Hemp rope", "C9A86A")
    sail = material("Weathered canvas", "E6D3A8")
    silver = [material(f"Fish {i}", c, 0.35) for i, c in enumerate(("9FB4BC", "7F98A6", "C3CFCF"))]
    gull, beak = material("Gull white", "F1EEE4"), material("Gull beak", "E0A43C")
    wing = material("Gull grey", "8E99A0")
    ginger = material("Ginger cat", "C9772F")
    green_lamp = glow("Starboard lamp", "7CE08A", 1.6)
    red_lamp = glow("Port lamp", "FF6A55", 1.6)

    def piling(x, z, high=0.46):
        k.rod((x, -0.85, z), (x, high, z), 0.158, pile, 9, 0.14)
        k.lathe((x, high, z), [(0, 0.172), (0.07, 0.158), (0.13, 0.075)], k.iron, 10)
        k.lathe((x, high - 0.2, z), [(0, 0.176), (0.05, 0.186), (0.1, 0.176)], rope, 10)

    def deck(x0, x1, z0, z1, along_x=False):
        span = (z1 - z0) if along_x else (x1 - x0)
        count = max(1, round(span / 0.19))
        for i in range(count):
            t = (i + 0.5) / count
            jitter = k.rng.uniform(-0.015, 0.015)
            if along_x:
                k.block(((x0 + x1) / 2 + jitter, 0.105, z0 + t * span),
                        (x1 - x0, 0.13, span / count * 0.93), k.plank, 0.025)
            else:
                k.block((x0 + t * span, 0.105, (z0 + z1) / 2 + jitter),
                        (span / count * 0.93, 0.13, z1 - z0), k.plank, 0.025)
        if along_x:
            for x in (x0 + 0.1, x1 - 0.1):
                k.block((x, -0.07, (z0 + z1) / 2), (0.26, 0.27, z1 - z0 + 0.14), k.timber, 0.04)
        else:
            for z in (z0 + 0.1, z1 - 0.1):
                k.block(((x0 + x1) / 2, -0.07, z), (x1 - x0 + 0.14, 0.27, 0.26), k.timber, 0.04)

    def rail(points, y=0.4):
        for (x0, z0), (x1, z1) in zip(points, points[1:]):
            k.path([(x0, y, z0), ((x0 + x1) / 2, y - 0.11, (z0 + z1) / 2), (x1, y, z1)],
                   [0.018, 0.018, 0.018], rope, 6)

    def lamp(x, z, glass=None):
        k.rod((x, 0.0, z), (x, 1.75, z), 0.095, k.timber, 8, 0.075)
        k.rod((x, 1.7, z), (x, 1.7, z + 0.28), 0.022, k.iron)
        if glass:
            k.block((x, 1.5, z + 0.3), (0.19, 0.22, 0.19), glass, 0.04)
            for dy in (-0.13, 0.13):
                k.block((x, 1.5 + dy, z + 0.3), (0.23, 0.05, 0.23), k.iron, 0.015)
        else:
            k.lantern(x, 1.48, z + 0.3)

    def crate(x, y, z, size, turn, fill=None):
        """Slatted sides between corner posts; open ones show their load."""
        c, s = math.cos(turn), math.sin(turn)

        def at(u, v, w):
            return (x + u * c + w * s, y + v, z - u * s + w * c)

        half = size / 2
        k.block(at(0, size * 0.47, 0), (size * 0.86, size * 0.86, size * 0.86), k.timber[1], 0.01,
                yaw=turn)
        for side in (-1, 1):
            for row in range(3):
                v = size * (0.17 + row * 0.31)
                k.block(at(0, v, side * half * 0.92), (size * 0.96, size * 0.25, size * 0.06), k.plank,
                        0.012, yaw=turn)
                k.block(at(side * half * 0.92, v, 0), (size * 0.06, size * 0.25, size * 0.96), k.plank,
                        0.012, yaw=turn)
            k.rod(at(-half * 0.8, size * 0.1, side * half), at(half * 0.8, size * 0.86, side * half),
                  size * 0.035, k.timber, 5)
            for end in (-1, 1):
                k.block(at(side * half * 0.92, half, end * half * 0.92),
                        (size * 0.13, size * 1.02, size * 0.13), k.timber, 0.012, yaw=turn)
        if fill:
            for i in range(9):
                u, w = (i % 3 - 1) * size * 0.25, (i // 3 - 1) * size * 0.25
                if fill == "fish":
                    fish(*at(u, size * 0.95 + (i % 2) * 0.02, w))
                else:
                    k.blob(at(u, size * 0.95 + k.rng.uniform(0, 0.04), w), (size * 0.14,) * 3, fill, 1)
        else:
            for i in range(4):
                k.block(at(0, size * 0.98, (i - 1.5) * size * 0.24), (size * 0.98, size * 0.07, size * 0.21),
                        k.plank, 0.012, yaw=turn)

    def barrel(x, y, z, size=1.0, lying=False, fill=None):
        """Bulging staves under iron hoops: standing, on its side along x, or open with a load."""
        def at(u, h, w):
            if lying:
                return (x + (h - 0.27) * size, y + (0.23 - w) * size, z + u * size)
            return (x + u * size, y + h * size, z + w * size)

        profile = ((0, 0.172), (0.1, 0.212), (0.27, 0.235), (0.44, 0.212), (0.54, 0.172))
        sides = 14
        loops = [[P(*at(math.cos(math.tau * i / sides) * r, h, math.sin(math.tau * i / sides) * r))
                  for i in range(sides)] for h, r in profile]
        for low, high in zip(loops, loops[1:]):
            for i in range(sides):
                j = (i + 1) % sides
                k.c.face([low[i], high[i], high[j], low[j]], k.plank[i % 3])
        k.c.face(loops[0], k.timber[1])
        for h, r in ((0.035, 0.19), (0.15, 0.226), (0.39, 0.226), (0.505, 0.19)):
            ringed = [[P(*at(math.cos(math.tau * i / sides) * (r + 0.008), h + d,
                             math.sin(math.tau * i / sides) * (r + 0.008)))
                       for i in range(sides)] for d in (-0.017, 0.017)]
            for i in range(sides):
                j = (i + 1) % sides
                k.c.face([ringed[0][i], ringed[1][i], ringed[1][j], ringed[0][j]], k.iron)
        lid = [P(*at(math.cos(math.tau * i / sides) * 0.155, 0.515, math.sin(math.tau * i / sides) * 0.155))
               for i in range(sides)]
        k.c.face(lid[::-1], k.timber[0] if fill else k.plank[1])
        for i in range(sides):
            j = (i + 1) % sides
            k.c.face([loops[-1][i], lid[i], lid[j], loops[-1][j]], k.timber[0])
        if fill:
            for i in range(9):
                a, r = i * 2.4, 0.04 + 0.012 * i
                spot = at(math.cos(a) * r, 0.545 + 0.008 * (9 - i), math.sin(a) * r)
                if fill == "fish":
                    fish(*spot)
                else:
                    k.blob(spot, (0.058 * size,) * 3, fill, 1)

    def sack(x, y, z, size=1.0):
        k.blob((x, y + 0.15 * size, z), (0.17 * size, 0.17 * size, 0.15 * size), sail, 2, 0.12)
        k.blob((x, y + 0.33 * size, z), (0.06 * size, 0.05 * size, 0.06 * size), rope, 1)

    def coil(x, y, z, r=0.19):
        """A rope flaked down in a spiral, its tail left loose."""
        points = []
        for i in range(57):
            a, t = i / 16 * math.tau, i / 56
            points.append((x + math.cos(a) * r * (1 - 0.6 * t), y + 0.022 + 0.04 * t,
                           z + math.sin(a) * r * (1 - 0.6 * t)))
        k.path(points[::-1] + [(x + r + 0.1, y + 0.02, z - 0.08), (x + r + 0.16, y + 0.02, z + 0.04)],
               [0.022] * 59, rope, 5)

    def line(a, b, sag=0.14, thick=0.017):
        points = [tuple(a[n] + (b[n] - a[n]) * i / 8 - (sag * math.sin(math.pi * i / 8) if n == 1 else 0)
                        for n in range(3)) for i in range(9)]
        k.path(points, [thick] * 9, rope, 5)

    def wrap(x, y, z, turns=4):
        for i in range(turns):
            k.lathe((x, y + i * 0.032, z), [(0, 0.1), (0.016, 0.119), (0.032, 0.1)], rope, 12)

    def hank(x, y, z, r=0.13):
        """A coil hung from a peg, facing out to sea."""
        for loop in range(4):
            points = [(x + loop * 0.012, y - r + math.sin(a) * r * 1.15, z + math.cos(a) * r * (0.82 + loop * 0.05))
                      for a in (math.tau * i / 14 for i in range(15))]
            k.path(points, [0.015] * 15, rope, 4)
        k.rod((x - 0.04, y, z), (x + 0.08, y, z), 0.022, k.iron, 6)

    def fender(x, z):
        k.lathe((x, -0.2, z), [(0, 0.045), (0.05, 0.085), (0.24, 0.085), (0.29, 0.045)], rope, 10)
        for h in (0.07, 0.2):
            k.lathe((x, -0.2 + h, z), [(0, 0.092), (0.03, 0.092)], k.timber, 10)
        k.rod((x, 0.09, z), (x, 0.16, z), 0.012, rope, 4)

    def ladder(x, z):
        for dz in (-0.15, 0.15):
            k.path([(x + 0.07, -0.55, z + dz), (x + 0.07, 0.24, z + dz), (x - 0.08, 0.3, z + dz)],
                   [0.028] * 3, k.timber, 6)
        for i in range(5):
            y = 0.1 - i * 0.14
            k.rod((x + 0.07, y, z - 0.15), (x + 0.07, y, z + 0.15), 0.018, k.plank, 5)

    def floats(x, y, z):
        """Glass net floats bunched on a cord."""
        glass = material("Sea glass", "5FA39A", 0.2)
        for dx, dy, dz, r in ((0, 0, 0, 0.11), (0.02, -0.16, 0.1, 0.09), (0.03, -0.19, -0.08, 0.08),
                              (0.05, -0.31, 0.01, 0.075)):
            k.blob((x + dx, y + dy, z + dz), (r,) * 3, glass, 2, 0.0)
            for i in range(10):
                a, b = math.tau * i / 10, math.tau * (i + 1) / 10
                k.rod((x + dx + math.cos(a) * r, y + dy, z + dz + math.sin(a) * r),
                      (x + dx + math.cos(b) * r, y + dy, z + dz + math.sin(b) * r), 0.009, rope, 4)
            k.rod((x, y + 0.14, z), (x + dx, y + dy + r, z + dz), 0.009, rope, 4)

    def net_heap(x, z, r=0.34):
        net = material("Tarred net", "5E6B52")
        for i in range(-3, 4):
            for across in (False, True):
                points = []
                for j in range(9):
                    u, w = i / 3.4 * r, (j / 4 - 1) * r
                    u, w = (w, u) if across else (u, w)
                    lift = max(0.0, 1 - (u * u + w * w) / (r * r))
                    points.append((x + u, 0.17 + 0.2 * lift + 0.015 * math.sin(9 * (u + w)), z + w))
                k.path(points, [0.008] * 9, net, 4)
        for i in range(7):
            a = i * math.tau / 7
            k.blob((x + math.cos(a) * r, 0.19, z + math.sin(a) * r), (0.045,) * 3, k.red if i % 2 else k.cream, 1)

    def oars(x, z):
        for dz in (-0.3, 0.3):
            k.rod((x, 0.15, z + dz), (x, 0.8, z + dz), 0.035, k.timber)
        k.rod((x, 0.75, z - 0.34), (x, 0.75, z + 0.34), 0.026, k.timber)
        for i, paint in enumerate((k.red[0], k.teal[0], k.cream)):
            w = z - 0.19 + i * 0.19
            k.rod((x + 0.16, 0.17, w), (x + 0.02, 1.18, w), 0.02, k.plank, 6)
            k.block((x - 0.005, 1.36, w), (0.035, 0.36, 0.12), paint, 0.014, roll=-0.14)

    def ring(x, y, z, r, thick, mats, across=False, sides=12):
        for i in range(sides):
            a, b = math.tau * i / sides, math.tau * (i + 1) / sides
            if across:
                k.rod((x, y + math.sin(a) * r, z + math.cos(a) * r),
                      (x, y + math.sin(b) * r, z + math.cos(b) * r), thick, mats, 6)
            else:
                k.rod((x + math.cos(a) * r, y + math.sin(a) * r, z),
                      (x + math.cos(b) * r, y + math.sin(b) * r, z), thick, mats, 6)

    def life_ring(x, y, z):
        for i in range(12):
            a = math.tau * i / 12
            k.blob((x + math.cos(a) * 0.17, y + math.sin(a) * 0.17, z), (0.055, 0.055, 0.05),
                   k.red[0] if i % 3 else k.cream, 1)

    def fish(x, y, z, hung=False):
        tone = silver[k.rng.randrange(3)]
        if hung:
            k.blob((x, y, z), (0.04, 0.11, 0.03), tone, 2, 0.04)
            k.block((x, y - 0.13, z), (0.08, 0.05, 0.015), tone, 0.005)
        else:
            k.blob((x, y, z), (0.11, 0.035, 0.045), tone, 2, 0.04)
            k.block((x - 0.13, y, z), (0.05, 0.015, 0.08), tone, 0.005)

    def seagull(x, y, z, face=1):
        k.blob((x, y + 0.1, z), (0.13, 0.085, 0.08), gull, 2, 0.04)
        k.blob((x + 0.1 * face, y + 0.19, z), (0.055, 0.055, 0.05), gull, 2, 0.02)
        k.rod((x + 0.14 * face, y + 0.19, z), (x + 0.22 * face, y + 0.17, z), 0.018, beak, 5, 0.006)
        for side in (-1, 1):
            k.block((x - 0.03 * face, y + 0.12, z + side * 0.075), (0.2, 0.05, 0.025), wing, 0.01)
            k.rod((x, y, z + side * 0.03), (x, y + 0.06, z + side * 0.03), 0.009, beak, 4)

    # ---- The quay and jetties, over the water ----
    # The origin follows DOCK offshore. Keep the landward rim and village on the bank.
    extension = 1.8
    deck(-1.25 - extension, 0.36, -6.0, 6.0)
    for i in range(34):
        z = -5.9 + i * 0.36
        if abs(z) > 0.8:
            k.block((-1.34 - extension, 0.06, z), (0.24, 0.16, 0.33), k.stone, 0.05)
    deck(0.36, 3.5, -2.5, -1.55, along_x=True)
    deck(2.75, 3.65, -3.9, -2.5)
    deck(0.36, 3.3, 1.6, 2.5, along_x=True)
    deck(0.36, 2.7, 5.1, 5.95, along_x=True)
    for x, z in ((0.36, -6.0), (0.36, -5.0), (0.36, -3.8), (0.36, -2.5), (1.35, -2.5), (2.75, -2.5),
                 (1.35, -1.55), (2.45, -1.55), (3.5, -1.55), (2.75, -3.9), (3.65, -3.9),
                 (3.65, -2.6), (0.36, -1.5), (0.36, -0.6), (0.36, 0.6), (0.36, 1.55), (1.35, 1.6),
                 (2.35, 1.6), (3.3, 1.6), (3.3, 2.5), (2.35, 2.5), (1.35, 2.5), (0.36, 3.7),
                 (0.36, 5.1), (1.5, 5.1), (2.7, 5.1), (2.7, 5.95), (1.5, 5.95), (0.36, 5.95),
                 (-1.2 - extension, 6.0), (-1.2 - extension, -6.0)):
        piling(x, z, 0.74 if x > 3.0 or abs(z) == 0.6 else 0.46)
    rail([(0.36, -0.6), (0.36, -1.5), (1.35, -1.55), (2.45, -1.55), (3.5, -1.55), (3.65, -2.6),
          (3.65, -3.9), (2.75, -3.9), (2.75, -2.5), (1.35, -2.5), (0.36, -2.5), (0.36, -3.8),
          (0.36, -5.0), (0.36, -6.0), (-1.2 - extension, -6.0)])
    rail([(0.36, 0.6), (0.36, 1.55), (1.35, 1.6), (2.35, 1.6), (3.3, 1.6), (3.3, 2.5), (2.35, 2.5),
          (1.35, 2.5), (0.36, 2.5)])

    # ---- Mooring lines to the harbour's boats, which the game floats in the side berths ----
    for a, b in (((0.36, 0.42, -5.0), (0.68, 0.78, -4.95)), ((0.36, 0.42, -3.8), (0.7, 0.78, -4.6)),
                 ((3.65, 0.62, -3.9), (3.85, 1.02, -4.7)), ((0.36, 0.42, 3.7), (0.78, 0.78, 3.85)),
                 ((3.3, 0.62, 2.5), (3.75, 0.92, 3.5)), ((2.7, 0.42, 5.1), (3.75, 0.92, 4.2)),
                 ((0.36, 0.42, 5.95), (0.82, 0.8, 7.1)), ((2.7, 0.42, 5.95), (3.8, 0.95, 6.95))):
        line(a, (b[0], b[1] - 0.3, b[2]))
    for x, z in ((0.36, -5.0), (0.36, -3.8), (0.36, 3.7), (2.7, 5.1), (0.36, 5.95), (2.7, 5.95)):
        wrap(x, 0.29, z)
    for x, z in ((3.65, -3.9), (3.3, 2.5)):
        wrap(x, 0.5, z)

    # ---- Harbour lights, lamps and colours ----
    lamp(3.45, -3.75, red_lamp)
    lamp(3.15, 1.75, green_lamp)
    for x, z in ((-1.1, -1.05), (-1.1, 1.05), (-1.1, -3.4), (-1.1, 4.6)):
        lamp(x - extension, z)
    k.rod((0.1, 0.1, 5.6), (0.1, 3.4, 5.6), 0.055, k.timber, 8, 0.03)
    k.block((0.48, 3.12, 5.6), (0.72, 0.44, 0.025), k.red[0], 0.006)
    k.block((0.48, 3.12, 5.617), (0.72, 0.11, 0.012), sail, 0.003)
    k.blob((0.1, 3.45, 5.6), (0.07, 0.07, 0.07), k.brass)
    seagull(3.65, 0.83, -2.6, -1)
    seagull(3.3, 0.83, 2.5)
    seagull(0.36, 0.55, -5.0, -1)

    # ---- The treadwheel crane, loading the fishing boat ----
    k.block((0.0, 0.3, 3.0), (0.5, 0.3, 0.5), k.timber, 0.05)
    k.rod((0.0, 0.3, 3.0), (0.0, 2.3, 3.0), 0.1, k.timber, 9, 0.075)
    k.rod((0.0, 2.2, 3.0), (1.35, 2.75, 3.5), 0.07, k.timber, 8, 0.05)
    k.rod((0.0, 1.35, 3.0), (0.75, 2.48, 3.28), 0.045, k.timber, 6)
    k.rod((1.33, 2.72, 3.49), (1.33, 1.5, 3.49), 0.013, rope, 4)
    for dx in (-0.18, 0.18):
        k.rod((1.33, 1.5, 3.49), (1.33 + dx, 1.22, 3.49), 0.01, rope, 4)
    crate(1.33, 0.86, 3.49, 0.38, 0.35)
    ring(-0.2, 0.92, 3.0, 0.5, 0.035, k.plank, across=True, sides=14)
    for i in range(7):
        a = math.tau * i / 7
        k.rod((-0.2, 0.92, 3.0), (-0.2, 0.92 + math.sin(a) * 0.5, 3.0 + math.cos(a) * 0.5), 0.022,
              k.timber, 5)

    # ---- Cargo along the water's edge ----
    for x, z, size, load in ((0.08, -5.62, 0.95, None), (-0.33, -5.5, 0.8, None), (0.06, -3.12, 0.9, k.red[0]),
                             (0.06, 2.0, 0.95, None), (-0.34, 2.14, 0.82, "fish"), (-0.3, 4.62, 0.95, None),
                             (3.33, -3.02, 0.82, "fish")):
        barrel(x, 0.155, z, size, fill=load)
    # Casks on their sides, chocked and ready to roll aboard.
    for x, y, z in ((-0.2, 0.155, 4.98), (-0.2, 0.155, 5.42), (-0.2, 0.5, 5.2)):
        barrel(x, y, z, 0.86, lying=True)
    for dz in (4.78, 5.62):
        k.block((-0.2, 0.2, dz), (0.34, 0.09, 0.09), k.timber, 0.02)
    for x, y, z, size, turn, load in (
            (0.0, 0.155, -4.4, 0.44, 0.2, None), (0.06, 0.155, -3.9, 0.32, -0.3, k.leaf[1]),
            (-0.01, 0.595, -4.4, 0.3, -0.15, None), (0.02, 0.155, 4.12, 0.4, 0.3, None),
            (-0.4, 0.155, 3.86, 0.34, -0.2, k.bloom[3]), (3.05, 0.155, -3.58, 0.36, 0.4, "fish"),
            (-0.55, 0.155, -4.15, 0.34, 0.1, k.red[2])):
        crate(x, y, z, size, turn, load)
    sack(-0.02, 0.155, 1.12)
    sack(0.0, 0.155, 1.4, 0.85)
    sack(-0.26, 0.155, 1.25, 0.75)
    for x, z, r in ((0.02, 0.86, 0.17), (0.0, -0.95, 0.19), (2.0, -1.86, 0.2), (3.0, 2.2, 0.2),
                    (2.3, 5.52, 0.21), (3.05, -2.75, 0.17)):
        coil(x, 0.155, z, r)
    hank(0.47, 0.42, -2.5)
    hank(0.47, 0.42, 1.55)
    hank(1.46, 0.42, 5.95, 0.11)
    for x, z in ((0.42, -3.2), (0.42, -5.45), (3.71, -3.25), (3.0, -1.5), (0.8, 1.55), (2.85, 2.56),
                 (0.42, 3.1), (0.42, 4.45), (1.9, 6.01)):
        fender(x, z)
    ladder(3.65, -2.95)
    ladder(2.72, 5.5)
    floats(3.42, 0.5, -1.52)
    floats(0.45, 0.42, 5.1)
    net_heap(1.85, 2.08)
    oars(-0.62, -5.0)
    # A bait bucket, and two rods set out over the end of the near jetty.
    k.lathe((3.02, 0.155, 1.78), [(0, 0.09), (0.19, 0.115)], k.teal, 10)
    k.lathe((3.02, 0.33, 1.78), [(0, 0.118), (0.025, 0.118)], k.iron, 10)
    for z, tip in ((1.95, 0.1), (2.32, -0.08)):
        k.rod((2.95, 0.15, z), (2.95, 0.36, z), 0.022, k.iron, 6)
        k.rod((2.75, 0.19, z), (4.15, 1.05, z + tip), 0.018, k.plank, 6, 0.006)
        k.rod((4.15, 1.05, z + tip), (4.3, -0.62, z + tip), 0.003, k.cream, 3)
    # Braces between the piles, and a kerb timber along the water's edge.
    for z0, z1 in ((-6.0, -5.0), (-5.0, -3.8), (-3.8, -2.5), (2.5, 3.7), (3.7, 5.1)):
        k.rod((0.39, -0.35, z0), (0.39, 0.0, z1), 0.035, pile, 5)
    for x0, x1, z in ((0.36, 1.35, -1.55), (1.35, 2.45, -1.55), (2.45, 3.5, -1.55), (0.36, 1.35, 1.6),
                      (1.35, 2.35, 1.6), (2.35, 3.3, 1.6)):
        k.rod((x0, -0.35, z), (x1, 0.0, z), 0.033, pile, 5)
    for z0, z1 in ((-5.9, -2.6), (2.6, 5.0)):
        k.block((0.27, 0.19, (z0 + z1) / 2), (0.1, 0.07, z1 - z0), k.timber, 0.02)

    # An anchor propped against a bollard.
    k.rod((0.1, 0.18, -2.05), (-0.1, 0.95, -2.05), 0.038, k.iron, 7)
    k.path([(-0.22, 0.42, -2.05), (0.1, 0.18, -2.05), (0.42, 0.36, -2.05)], [0.03, 0.04, 0.03],
           k.iron)
    k.rod((-0.24, 0.8, -2.05), (0.08, 0.88, -2.05), 0.025, k.iron, 6)
    ring(-0.12, 1.04, -2.05, 0.09, 0.02, k.iron, sides=9)
    # Lobster pots, stacked.
    for x, y, z in ((3.15, 0.155, -2.15), (3.15, 0.155, -2.55), (3.17, 0.42, -2.35),
                    (1.2, 0.155, 5.4)):
        for dz in (-0.14, 0.14):
            ring(x, y + 0.11, z + dz, 0.11, 0.012, rope, sides=8)
        for i in range(8):
            a = math.tau * i / 8
            u, v = x + math.cos(a) * 0.11, y + 0.11 + math.sin(a) * 0.11
            k.rod((u, v, z - 0.14), (u, v, z + 0.14), 0.009, k.timber, 4)

    # ---- The harbour master's house, on the bank ----
    bank_start = len(k.c.points)
    cx, cz = -2.75, -4.4
    k.block((cx, 1.12, cz), (2.3, 1.95, 1.75), k.teal[0], 0.05)
    k.footing(cx - 1.18, cx + 1.18, cz - 0.9, cz + 0.9, 0.34)
    for i in range(1, 11):
        k.block((cx - 1.15 + i * 0.21, 1.15, cz + 0.885), (0.022, 1.7, 0.03), k.teal[1], 0.004)
    for dx in (-1.14, 1.14):
        for dz in (-0.87, 0.87):
            k.block((cx + dx, 1.12, cz + dz), (0.16, 2.0, 0.16), k.cream, 0.035)
    for dz in (-0.83, 0.83):
        k.gable_wall(cx, 1.16, 2.08, 2.98, cz + dz, k.plaster)
    k.gable_roof(cx, 2.05, 3.15, 1.45, cz - 1.15, cz + 1.18, k.red, 8, 0.25)
    k.door(cx - 0.5, cz + 0.89, 0.76, 1.7, k.plank, 0.18)
    k.window(cx + 0.5, 1.15, cz + 0.9, 0.55, 0.55)
    k.window(cx - 1.18, 1.15, cz, 0.42, 0.45, shutters=False, box=False, yaw_side=True)
    k.window(cx, 2.45, cz + 0.88, 0.3, 0.3, shutters=False, box=False)
    k.lantern(cx + 0.02, 1.5, cz + 1.0)
    life_ring(cx + 1.02, 1.0, cz + 0.95)
    for row in range(7):
        k.block((cx + 0.7, 2.45 + row * 0.16, cz - 0.4), (0.36, 0.15, 0.36), k.stone, 0.05)
    k.block((cx + 0.7, 3.6, cz - 0.4), (0.46, 0.08, 0.46), k.stone[3], 0.03)
    k.barrel(cx + 1.45, cz + 0.5, 1.0)
    k.pot(cx - 1.05, cz + 1.2, 1.1)
    k.block((cx + 0.55, 0.28, cz + 1.25), (0.8, 0.06, 0.26), k.plank, 0.02)
    for dx in (0.22, 0.88):
        k.block((cx + dx, 0.14, cz + 1.25), (0.08, 0.26, 0.22), k.timber, 0.02)

    # ---- The warehouse, further back ----
    cx, cz = -7.55, -4.6
    k.block((cx, 1.15, cz), (2.9, 2.0, 2.1), k.plank[0], 0.05)
    k.footing(cx - 1.48, cx + 1.48, cz - 1.08, cz + 1.08, 0.36)
    for i in range(1, 16):
        k.block((cx - 1.45 + i * 0.18, 1.2, cz + 1.065), (0.025, 1.8, 0.03), k.timber, 0.004)
    for dx in (-1.43, 1.43):
        for dz in (-1.04, 1.04):
            k.block((cx + dx, 1.15, cz + dz), (0.18, 2.05, 0.18), k.timber, 0.04)
    for dz in (-1.0, 1.0):
        k.gable_wall(cx, 1.46, 2.12, 3.2, cz + dz, k.plank)
    k.gable_roof(cx, 2.08, 3.36, 1.78, cz - 1.35, cz + 1.4, k.tile, 9, 0.28)
    for side in (-1, 1):
        x = cx + side * 0.34
        k.block((x, 0.88, cz + 1.1), (0.64, 1.45, 0.07), k.teal, 0.02)
        for y in (0.45, 1.3):
            k.block((x, y, cz + 1.15), (0.6, 0.09, 0.03), k.iron, 0.008)
        k.block((x, 0.88, cz + 1.15), (0.08, 1.7, 0.03), k.teal[1], 0.008, roll=side * 0.4)
    k.block((cx, 1.66, cz + 1.1), (1.5, 0.12, 0.12), k.timber, 0.03)
    # The loft hatch and its hoist.
    k.block((cx, 2.42, cz + 1.09), (0.55, 0.6, 0.06), k.timber[1], 0.02)
    k.rod((cx, 2.9, cz + 1.0), (cx, 2.9, cz + 1.72), 0.05, k.timber, 8)
    k.rod((cx, 2.88, cz + 1.66), (cx, 1.9, cz + 1.66), 0.011, rope, 4)
    sack(cx, 1.6, cz + 1.66, 1.1)
    for x, y, z, size in ((1.85, 0, 0.6, 0.55), (1.8, 0.55, 0.6, 0.4), (1.85, 0, -0.1, 0.45)):
        crate(cx + x, y, cz + z, size, 0.2)
    for i in range(3):
        sack(cx - 1.75 - i * 0.05, 0, cz + 0.7 - i * 0.33, 1.2)
    # A handcart left by the doors.
    k.block((cx - 1.0, 0.4, cz + 1.75), (0.8, 0.09, 0.48), k.plank, 0.02)
    for dz in (-0.28, 0.28):
        ring(cx - 1.15, 0.22, cz + 1.75 + dz, 0.2, 0.028, k.timber)
        for a in (0.0, 1.57):
            k.rod((cx - 1.15 - math.cos(a) * 0.2, 0.22 - math.sin(a) * 0.2, cz + 1.75 + dz),
                  (cx - 1.15 + math.cos(a) * 0.2, 0.22 + math.sin(a) * 0.2, cz + 1.75 + dz), 0.015,
                  k.timber, 4)
        k.rod((cx - 0.65, 0.4, cz + 1.75 + dz * 0.7), (cx - 0.2, 0.55, cz + 1.75 + dz * 0.7), 0.025,
              k.timber, 6)
    sack(cx - 1.1, 0.45, cz + 1.75, 0.9)
    # Cut timber waiting for a ship.
    for row, count in enumerate((5, 4, 3)):
        for i in range(count):
            z = cz - 0.5 + i * 0.19 + row * 0.095
            k.rod((cx + 1.62, 0.09 + row * 0.16, z - 1.0), (cx + 2.6, 0.09 + row * 0.16, z - 1.0),
                  0.095, k.timber, 8)

    # ---- The fish market ----
    cx, cz = -2.65, 3.3
    for dx in (-0.95, 0.95):
        for dz, top in ((-0.62, 1.95), (0.62, 1.6)):
            k.rod((cx + dx, 0, cz + dz), (cx + dx, top, cz + dz), 0.055, k.timber, 8)
    for i in range(11):
        x = cx - 1.0 + i * 0.2
        cloth = k.cream if i % 2 else k.red[0]
        k.block((x, 1.82, cz + 0.02), (0.198, 0.05, 1.62), cloth, 0.012, pitch=0.27)
        k.rod((x - 0.095, 1.57, cz + 0.83), (x + 0.095, 1.57, cz + 0.83), 0.06, cloth, 8)
    k.block((cx, 0.66, cz + 0.42), (1.85, 0.1, 0.6), k.plank[1], 0.02)
    k.block((cx, 0.34, cz + 0.62), (1.8, 0.55, 0.08), k.teal, 0.02)
    for i in range(5):
        for j in range(2):
            fish(cx - 0.68 + i * 0.34, 0.75, cz + 0.28 + j * 0.24)
    k.rod((cx - 0.9, 1.52, cz - 0.55), (cx + 0.9, 1.52, cz - 0.55), 0.02, rope, 5)
    for i in range(8):
        fish(cx - 0.75 + i * 0.215, 1.34, cz - 0.55, hung=True)
    for x, z in ((1.3, 0.35), (1.35, -0.2)):
        k.barrel(cx + x, cz + z, 0.85)
        for i in range(6):
            fish(cx + x + k.rng.uniform(-0.08, 0.08), 0.46 + i * 0.012,
                 cz + z + k.rng.uniform(-0.1, 0.1))
    crate(cx - 1.35, 0, cz + 0.4, 0.42, 0.25)
    crate(cx - 1.4, 0.42, cz + 0.38, 0.32, -0.15)
    # Scales, and the harbour cat keeping an eye on the catch.
    k.rod((cx + 0.82, 0.71, cz + 0.3), (cx + 0.82, 1.05, cz + 0.3), 0.015, k.brass, 6)
    k.rod((cx + 0.68, 1.05, cz + 0.3), (cx + 0.96, 1.05, cz + 0.3), 0.012, k.brass, 5)
    for dx in (-0.14, 0.14):
        k.lathe((cx + 0.82 + dx, 0.88, cz + 0.3), [(0, 0.075), (0.02, 0.085)], k.brass, 10)
    k.blob((cx - 0.35, 0.13, cz + 1.15), (0.2, 0.12, 0.14), ginger, 2, 0.06)
    k.blob((cx - 0.16, 0.2, cz + 1.2), (0.085, 0.08, 0.075), ginger, 2, 0.04)
    for dz in (-0.04, 0.04):
        k.rod((cx - 0.14, 0.26, cz + 1.2 + dz), (cx - 0.13, 0.33, cz + 1.2 + dz), 0.025, ginger, 4, 0.004)
    k.path([(cx - 0.52, 0.1, cz + 1.15), (cx - 0.6, 0.07, cz + 1.32), (cx - 0.4, 0.06, cz + 1.4)],
           [0.04, 0.035, 0.025], ginger, 6)

    # ---- Ties between them: a net rack, a signpost and a string of lights ----
    for x in (-2.95, -1.75):
        k.rod((x, 0, -2.45), (x, 1.05, -2.45), 0.036, k.timber)
    k.rod((-3.0, 1.02, -2.45), (-1.7, 1.02, -2.45), 0.028, k.timber)
    for i in range(12):
        x = -2.9 + i * 0.1
        k.rod((x, 1.01, -2.45), (x - 0.06, 0.25, -2.38), 0.007, rope, 4)
    for h in (0.84, 0.64, 0.44):
        k.rod((-2.95, h, -2.39), (-1.75, h - 0.04, -2.39), 0.007, rope, 4)
    for x in (-2.7, -2.35, -2.0):
        k.blob((x, 1.03, -2.42), (0.065, 0.065, 0.065), k.red)
    k.rod((-1.75, 0, 1.45), (-1.75, 1.35, 1.45), 0.05, k.timber, 8)
    for y, lean, long in ((1.22, 0.12, 0.62), (0.98, -0.3, 0.52)):
        k.block((-1.75 + lean, y, 1.5), (long, 0.17, 0.05), k.plank, 0.02)
    posts = [(-1.7, 2.68), (-1.45, -2.9)]
    for x, z in posts:
        k.rod((x, 0, z), (x, 2.3, z), 0.04, k.timber, 8, 0.03)
    bulb = glow("Harbour bulb", "FFD58A", 1.8)
    (ax, az), (bx, bz) = posts
    previous = (ax, 2.28, az)
    for i in range(1, 15):
        t = i / 14
        at = (ax + (bx - ax) * t, 2.28 - math.sin(math.pi * t) * 0.34, az + (bz - az) * t)
        k.rod(previous, at, 0.008, k.iron, 4)
        if i < 14:
            k.blob((at[0], at[1] - 0.07, at[2]), (0.045, 0.06, 0.045), bulb, 1)
        previous = at

    k.c.points[bank_start:] = [(x - extension, y, z) for x, y, z in k.c.points[bank_start:]]


def outrigger(k):
    hull = [material(f"Hull paint {i}", c, 0.75) for i, c in enumerate(("205A70", "1B4C60", "2B6A80"))]
    linen = [material(f"Sailcloth {i}", c) for i, c in enumerate(("F0DFB4", "E6D2A2"))]
    vermilion = material("Vermilion canvas", "CC4F2C")
    stations = [(-1.62, 0.34, 0.12, -0.34), (-1.3, 0.62, 0.11, -0.45), (-0.7, 0.76, 0.1, -0.5),
                (0.0, 0.8, 0.09, -0.54), (0.72, 0.68, 0.13, -0.47), (1.35, 0.44, 0.2, -0.33),
                (1.72, 0.17, 0.28, -0.18), (1.9, 0.03, 0.34, -0.05)]
    cross = [(-1, 1), (-0.93, 0.72), (-0.72, 0.4), (-0.38, 0.14), (0, 0), (0.38, 0.14),
             (0.72, 0.4), (0.93, 0.72), (1, 1)]
    rows = [[P(beam * f, keel + (rim - keel) * rise, z) for f, rise in cross]
            for z, beam, rim, keel in stations]
    for low, high in zip(rows, rows[1:]):
        for i in range(len(cross) - 1):
            paint = k.cream if i in (0, 7) else hull[min(i, 7 - i) % 3]
            k.c.face([low[i], high[i], high[i + 1], low[i + 1]], paint)
    k.c.face(rows[0], hull[1])
    for side in (-1, 1):
        k.path([(side * b, rim + 0.035, z) for z, b, rim, _ in stations],
               [0.058] * len(stations), k.timber, 8)
    for i in range(9):
        x = -0.6 + i * 0.15
        reach = max(0.45, 1.45 - abs(x) * 1.3)
        k.block((x, -0.035, -0.08 - abs(x) * 0.12), (0.142, 0.05, reach * 2), k.plank, 0.012)
    for z in (-1.14, 0.8):
        k.block((0, 0.13, z), (1.2, 0.09, 0.27), k.plank, 0.03)
    k.rod((0, -0.08, 0.95), (0, 2.6, 0.95), 0.058, k.timber, 9, 0.035)
    k.path([(0, -0.05, -1.62), (0.1, 0.16, -1.5), (0.24, 0.17, -1.05)], [0.035] * 3, k.plank)
    k.block((0, -0.28, -1.68), (0.08, 0.52, 0.26), k.timber, 0.025)
    for side in (-1, 1):
        for z in (-0.87, 0.56):
            k.path([(side * 0.5, 0.14, z), (side * 0.9, 0.27, z), (side * 1.27, 0.03, z)],
                   [0.052] * 3, k.plank)
            k.rod((side * 1.27, -0.01, z - 0.08), (side * 1.27, -0.01, z + 0.08), 0.125, vermilion, 9)
        k.path([(side * 1.27, y, z) for y, z in
                ((0.24, -1.46), (0.02, -1.08), (-0.05, 0), (0.02, 1.05), (0.3, 1.44))],
               [0.035, 0.1, 0.108, 0.1, 0.03], [k.cream], 9)
    sheet = []
    for row in range(8):
        t = row / 7
        span = 1.36 - 0.5 * t
        sheet.append([P(-span * u, 0.82 + t * (1.38 - u * 0.25) - math.sin(math.pi * u) * 0.11 * (1 - t),
                        0.95 - 0.16 * u + math.sin(math.pi * u) * math.sin(math.pi * t) * 0.26)
                      for u in (c / 7 for c in range(8))])
    for row in range(7):
        paint = vermilion if row in (0, 5) else linen[row % 2]
        for col in range(7):
            k.c.face([sheet[row][col], sheet[row][col + 1], sheet[row + 1][col + 1],
                      sheet[row + 1][col]], paint)
    k.path([(0, 2.2, 0.96), (-0.5, 2.1, 0.9), (-0.9, 1.95, 0.84)], [0.032] * 3, k.plank)
    k.path([(0, 0.79, 0.96), (-0.74, 0.79, 0.86), (-1.4, 0.78, 0.76)], [0.034] * 3, k.plank)
    k.c.face([P(0, 2.6, 0.95), P(-0.72, 2.48, 0.87), P(0, 2.34, 0.95)], vermilion)
    k.barrel(0.42, -0.72, 0.5, -0.02)
    k.lantern(0, 0.62, 1.66)
    k.rod((0, 0.25, 1.5), (0, 0.72, 1.52), 0.022, k.iron)


def brace(k, x, y, z, along_x, inward, reach=0.42):
    """A knee brace from a post up to its beam, running along x or z toward `inward`."""
    foot = (x, y - reach, z)
    head = (x + inward * reach, y, z) if along_x else (x, y, z + inward * reach)
    k.rod(foot, head, 0.06, k.timber, 4)


def drying_station(k):
    """An open-fronted timber shed with two rails for curing; the front faces +z."""
    for i in range(10):
        k.block((-1.26 + i * 0.28, 0.07, 0), (0.265, 0.14, 1.9), k.plank, 0.03)
    for x in (-1.3, 1.3):
        for z in (-0.85, 0.85):
            k.block((x, 1.07, z), (0.27, 1.9, 0.27), k.timber, 0.045)
            k.block((x, 0.2, z), (0.34, 0.14, 0.34), k.stone, 0.04)
            brace(k, x, 1.94, z, True, -1 if x > 0 else 1)
            brace(k, x, 1.94, z, False, -1 if z > 0 else 1)
    for z in (-0.85, 0.85):
        k.block((0, 1.98, z), (3.02, 0.24, 0.24), k.timber, 0.05)
    for x in (-1.3, 1.3):
        k.block((x, 1.98, 0), (0.22, 0.2, 2.02), k.timber, 0.045)
    for i in range(12):
        k.block((-1.21 + i * 0.22, 1.02, -0.9), (0.13, 1.76, 0.06), k.plank, 0.02)
    for z in (-0.86, 0.86):
        k.gable_wall(0, 1.3, 2.02, 2.72, z, k.plank)
    k.gable_roof(0, 1.96, 2.82, 1.68, -1.15, 1.15, k.red, 6, 0.26)
    for rail, z in ((1.82, 0.5), (1.3, -0.42)):
        k.rod((-1.3, rail, z), (1.3, rail, z), 0.035, k.timber)
    for y in (0.45, 0.8):
        k.block((0.72, y, -0.55), (0.95, 0.06, 0.4), k.timber, 0.02)
        for x in (0.42, 0.72, 1.02):
            k.lathe((x, y + 0.03, -0.55), [(0, 0.085), (0.19, 0.085), (0.21, 0.06)], k.teal, 10)
    k.block((-0.82, 0.3, -0.45), (0.62, 0.34, 0.46), k.plank, 0.04)
    k.block((-0.82, 0.5, -0.45), (0.68, 0.08, 0.52), k.timber, 0.03)
    k.barrel(1.62, 0.55, 1.0)
    k.lantern(1.3, 1.55, 1.06)
    k.pot(-1.62, 0.8, 1.0)


def nursery(k, size):
    """The greenhouse's little sibling: open to +z. Sizes 0 to 2, with add-ons the game hides."""
    pane = material("Greenhouse glass", "BFE0D4", 0.15)
    pane.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.28
    pane.surface_render_method = "BLENDED"
    brick = [material(f"Brick {i}", c) for i, c in enumerate(("B0603F", "9E5236", "BD7049"))]
    roof = material("Nursery roof", "3F7A74")
    trim = material("Nursery trim", "E8DABA")
    soil = material("Potting soil", "4A3324")
    hw, hd, wall, ridge = ((1.15, 0.85, 1.45, 2.05), (1.4, 0.95, 1.6, 2.35),
                           (1.6, 1.1, 1.8, 2.75))[size]
    k.block((0, 0.04, 0.05), (hw * 2 + 0.2, 0.08, hd * 2 + 0.3), k.stone[2], 0.02)

    # A low brick wall at the back and sides, with glass over the back.
    count = round(hw * 2 / 0.28)
    for i in range(count):
        k.block((-hw + (i + 0.5) * hw * 2 / count, 0.24, -hd), (hw * 2 / count - 0.02, 0.32, 0.16),
                brick, 0.015)
    deep = round(hd * 2 / 0.32)
    for x in (-hw, hw):
        for i in range(deep):
            k.block((x, 0.24, -hd + (i + 0.5) * hd * 2 / deep), (0.16, 0.32, hd * 2 / deep - 0.02),
                    brick, 0.015)
        k.block((x, 0.44, 0), (0.22, 0.08, hd * 2), trim, 0.025)
        for z in (-hd, hd):
            k.block((x, wall / 2 + 0.04, z), (0.27, wall, 0.27), k.timber, 0.045)
            k.block((x, 0.11, z), (0.34, 0.14, 0.34), k.stone, 0.04)
            k.block((x, wall * 0.62, z), (0.3, 0.07, 0.3), trim, 0.02)
            brace(k, x, wall - 0.06, z, True, -1 if x > 0 else 1, 0.34)
        k.block((x, wall, 0), (0.24, 0.22, hd * 2 + 0.34), k.timber, 0.05)
    k.block((0, 0.44, -hd), (hw * 2 + 0.2, 0.08, 0.22), trim, 0.025)
    k.block((0, (wall + 0.44) / 2, -hd), (hw * 2, wall - 0.44, 0.02), pane, 0.005)
    for i in range(1, 6):
        k.block((-hw + i * hw / 3, (wall + 0.44) / 2, -hd), (0.06, wall - 0.44, 0.06), trim, 0.014)
    for z in (-hd, hd):
        k.block((0, wall, z), (hw * 2 + 0.44, 0.22, 0.23), k.timber, 0.05)
        k.rod((0, wall, z), (0, ridge, z), 0.03, trim, 6)

    # A glass gable roof with painted rafters, ridge and a striped awning over the way in.
    lean = math.atan2(ridge - wall, hw)
    run = math.hypot(hw, ridge - wall)
    for side in (-1, 1):
        k.block((side * hw / 2, (wall + ridge) / 2 + 0.02, 0), (run, 0.02, hd * 2), pane, 0.005,
                roll=-side * lean)
        for i in range(5):
            z = -hd + i * hd / 2
            k.block((side * hw / 2, (wall + ridge) / 2 + 0.05, z), (run + 0.12, 0.07, 0.13), roof,
                    0.012, roll=-side * lean)
        k.block((side * (hw - 0.02), wall + 0.06, 0), (0.2, 0.09, hd * 2 + 0.2), roof, 0.02,
                roll=-side * lean)
    k.block((0, ridge + 0.05, 0), (0.3, 0.14, hd * 2 + 0.22), roof, 0.035)
    stripes = 2 * round(hw / 0.22) + 1
    width = (hw * 2 + 0.14) / stripes
    for i in range(stripes):
        k.block((-hw - 0.07 + (i + 0.5) * width, wall - 0.12, hd + 0.2),
                (width, 0.05, 0.36), roof if i % 2 == 0 else trim, 0.012, pitch=0.4)

    # Benches of seed trays: one, then two, then two with a shelf above.
    benches = ((-1,), (-1, 1), (-1, 1))[size]
    long = hd * 2 - 0.4
    for side in benches:
        x = side * (hw - 0.5)
        for y in ((0.6, 1.14) if size == 2 else (0.6,)):
            k.block((x, y, -0.08), (0.72, 0.07, long), k.plank, 0.02)
            for row in range(3):
                z = -0.08 - long / 2 + (row + 0.5) * long / 3
                k.block((x, y + 0.08, z), (0.6, 0.09, long / 3 - 0.1), k.clay, 0.015)
                k.block((x, y + 0.13, z), (0.52, 0.04, long / 3 - 0.18), soil, 0.008)
                for i in range(4):
                    for j in (-0.08, 0.08):
                        k.blob((x - 0.19 + i * 0.127, y + 0.19, z + j), (0.045, 0.06, 0.045),
                               k.leaf, 1, 0.3)
        for z in (-0.08 - long / 2 + 0.06, -0.08 + long / 2 - 0.06):
            height = 1.1 if size == 2 else 0.56
            for dx in (-0.32, 0.32):
                k.block((x + dx, height / 2 + 0.04, z), (0.07, height, 0.07), k.timber, 0.02)
    if size == 0:
        for i in range(3):
            k.pot(0.45 + i * 0.22, -0.45 + i * 0.3, 0.9)
    for i in range(3):
        k.pot(-0.3 + i * 0.3, -hd + 0.25, 0.9)
    k.barrel(hw + 0.3, -0.4, 0.9)

    # Add-ons, each in materials of its own so the game can show it once bought.
    box = material("Addon flowers box", "8A5A38")
    green = material("Addon flowers leaf", "6F8F45")
    blooms = [material(f"Addon flowers bloom {i}", c) for i, c in enumerate(("D86B5A", "E8B64A"))]
    for x in (-hw * 0.62, hw * 0.62):
        k.block((x, 0.2, hd + 0.24), (hw * 0.6, 0.22, 0.22), box, 0.03)
        for i in range(7):
            u = x - hw * 0.25 + i * hw * 0.083
            k.blob((u, 0.34, hd + 0.24), (0.09, 0.08, 0.09), green, 1, 0.3)
            k.blob((u, 0.43, hd + 0.24 + (i % 2) * 0.06 - 0.03), (0.055, 0.055, 0.055),
                   blooms[i % 2], 1)
    iron = material("Addon lamps iron", "33302E")
    glow = material("Addon lamps glow", "FFD27A")
    glow.node_tree.nodes["Principled BSDF"].inputs["Emission Color"].default_value = (1.0, 0.55, 0.18, 1.0)
    glow.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 2.5
    for x in (-hw - 0.12, hw + 0.12):
        z = hd + 0.12
        k.rod((x, 0.04, z), (x, 1.05, z), 0.035, iron)
        k.blob((x, 1.17, z), (0.11, 0.13, 0.11), glow, 1)
        k.block((x, 1.34, z), (0.28, 0.07, 0.28), iron, 0.02)
    brass = material("Addon vane brass", "C9A24C", 0.35)
    top = ridge + 0.12
    k.rod((0, top, 0), (0, top + 0.6, 0), 0.028, brass)
    k.blob((0, top + 0.63, 0), (0.07, 0.07, 0.07), brass)
    k.block((0, top + 0.46, 0), (0.6, 0.04, 0.03), brass, 0.008, yaw=0.6)
    k.block((0.23, top + 0.46, -0.16), (0.16, 0.16, 0.03), brass, 0.008, yaw=0.6)


# name -> (builder, file under assets/farm, export scale)
MODELS = {
    "farmhouse": (farmhouse, "farmhouse", 1.0),
    "greenhouse": (greenhouse, "world/greenhouse", 1.0),
    "water-tower": (water_tower, "world/water-tower", 1.0),
    "lighthouse": (lighthouse, "cape-beacon", 1.0),
    "terrace": (terrace, "luzon-terrace", 1.0),
    "coop-wood": (coop_wood, "coop-wood", 1.0),
    "coop-trim": (coop_trim, "coop-trim", 1.0),
    "outrigger": (outrigger, "lantern-outrigger", 1.0),
    "pier": (pier, "pier", 1.0),
    "drying-station": (drying_station, "world/drying-station", 1.0),
    "nursery-1": (lambda k: nursery(k, 0), "world/nursery-1", 1.0),
    "nursery-2": (lambda k: nursery(k, 1), "world/nursery-2", 1.0),
    "nursery-3": (lambda k: nursery(k, 2), "world/nursery-3", 1.0),
    # The game sows these itself, a step for each level.
    "terrace-1": (lambda k: terrace(k, 1, False), "world/terrace-1", 1.0),
    "terrace-2": (lambda k: terrace(k, 2, False), "world/terrace-2", 1.0),
    "terrace-3": (lambda k: terrace(k, 3, False), "world/terrace-3", 1.0),
}


if __name__ == "__main__":
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for seed, (name, (build, file, scale)) in enumerate(MODELS.items()):
        if wanted and name not in wanted:
            continue
        bpy.ops.wm.read_factory_settings(use_empty=True)
        # The storefront that was second here moved to model-shops.py; keep the old seeds.
        kit = Kit(seed + 7 + (seed > 0))
        build(kit)
        kit.c.build(name)
        bpy.ops.object.select_all(action="SELECT")
        bpy.context.view_layer.objects.active = bpy.data.objects[name]
        if len(bpy.context.selected_objects) > 1:
            bpy.ops.object.join()
        obj = bpy.context.view_layer.objects.active
        obj.data.transform(obj.matrix_world)
        obj.matrix_world.identity()
        obj.data.transform(Matrix.Scale(scale, 4))
        bpy.ops.export_scene.gltf(filepath=str(assets / (file + ".glb")), export_format="GLB")
