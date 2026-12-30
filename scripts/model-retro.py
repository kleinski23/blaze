"""Retro furniture, gadgets and house plants for the farmhouse, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-retro.py -- [name ...]

Written to `assets/farm/home` beside the pieces of `scripts/model-interior.py`, by the same
rules: x right, y up, front toward +Z, about the middle of a footprint of whole metre tiles.
Hangings have the wall behind them at z = 0. Nothing carries a real brand.

The look is that of `doc/art-reference/items/furniture-decor.png`: chunky walnut with rounded,
paler edges, plump cushions, and shade painted into the corners. `finish` paints the shade.
"""
import math
import runpy
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

base = runpy.run_path(str(Path(__file__).with_name("model-buildings.py")))
Kit, P, material, glow, assets = (base[n] for n in ("Kit", "P", "material", "glow", "assets"))


class Retro(Kit):
    """The farm's own paints, and the browns, oranges and beiges of these pieces."""

    def __init__(self, seed):
        super().__init__(seed)
        # The faces that round off an edge, by index, to be painted paler.
        self.edges = set()

        def tones(name, *colors):
            return [material(f"{name} {i}", color, 0.75) for i, color in enumerate(colors)]

        self.timber = tones("Walnut", "7F4F33", "6D412A", "8E5C3C")
        self.plank = tones("Oak", "B07B4C", "A46F42", "BD8A59")
        self.teal = tones("Room teal", "40696A", "365B5C", "5A8482")
        self.red = tones("Terracotta", "B9674A", "A1543B", "C97C5C")
        self.plum = tones("Plum", "7B4A5E", "673C4E", "8E5C70")
        self.moss = tones("Moss", "6E7B45", "5D6A3A", "838F58")
        self.ivy = tones("Leaf", "65803F", "7A9449", "4B6533")
        self.leaf = self.ivy
        self.linen = tones("Linen", "EFE2C6", "E2D2B0", "F6ECD6")
        self.cream = self.linen[0]
        self.orange = material("Burnt orange", "C4622D", 0.7)
        self.mustard = material("Mustard", "D9A036", 0.7)
        self.brown = material("Cocoa", "5A3626", 0.7)
        self.beige = material("Computer beige", "D9CDB0", 0.6)
        self.putty = material("Computer putty", "B9AC90", 0.6)
        self.black = material("Black plastic", "26272B", 0.4)
        self.grey = material("Grey plastic", "6F7276", 0.5)
        self.chrome = material("Chrome", "C9CDCE", 0.25)
        self.mint = material("Mint enamel", "9CCBB4", 0.35)
        self.rattan = material("Rattan", "C79A5B", 0.8)
        self.rope = material("Cotton rope", "E8DCC0", 0.95)
        self.vinyl = material("Vinyl", "1B1A1E", 0.3)
        self.sand = material("Tank sand", "E2C993", 0.9)
        self.warm = glow("Warm bulb", "FFCF8A", 2.2)
        self.amber = glow("Amber shade", "F2A04A", 1.3)


    def block(self, at, size, mats, bevel=0.025, roll=0.0, yaw=0.0, pitch=0.0):
        """A box with rounded edges. Small ones keep a plain chamfer."""
        half = [s / 2 for s in size]
        b = min(bevel, *[h * 0.96 for h in half])
        steps = 0 if b < 0.012 else 1 if b < 0.035 else 2 if b < 0.07 else 3
        if not steps:
            first = len(self.c.faces)
            super().block(at, size, mats, bevel, roll, yaw, pitch)
            self.edges.update(range(first + 6, len(self.c.faces)))
            return
        turn = (Matrix.Rotation(yaw, 3, "Z") @ Matrix.Rotation(-roll, 3, "Y")
                @ Matrix.Rotation(pitch, 3, "X"))
        centre, mat = P(*at), self.pick(mats)
        lean = [math.tan(math.pi / 4 * i / steps) for i in range(steps + 1)]
        marks = [(-1, t) for t in reversed(lean)] + [(1, t) for t in lean]
        for axis in range(3):
            u, w = (axis + 1) % 3, (axis + 2) % 3
            for sign in (-1, 1):
                grid = []
                for su, tu in marks:
                    row = []
                    for sw, tw in marks:
                        way = [0.0] * 3
                        way[axis], way[u], way[w] = sign, su * tu, sw * tw
                        long = math.sqrt(sum(v * v for v in way))
                        signs = [0] * 3
                        signs[axis], signs[u], signs[w] = sign, su, sw
                        row.append(centre + turn @ P(*[signs[i] * (half[i] - b) + b * way[i] / long for i in range(3)]))
                    grid.append(row)
                for i in range(len(marks) - 1):
                    for j in range(len(marks) - 1):
                        face = [grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]
                        # The game's axes are mirrored into Blender's, so this side winds the other way.
                        if i != steps or j != steps:
                            self.edges.add(len(self.c.faces))
                        self.c.face(face if sign > 0 else face[::-1], mat)

    def rod(self, a, b, radius, mats, sides=7, end=None):
        super().rod(a, b, radius, mats, sides if radius < 0.01 else max(sides, 10 if radius < 0.03 else 16), end)

    def path(self, points, radii, mats, sides=7):
        super().path(points, radii, mats, sides if max(radii) < 0.01 else max(sides, 9))

    def lathe(self, at, rings, mats, sides=14, yaw=0.0):
        super().lathe(at, rings, mats, sides if max(r for _, r in rings) < 0.03 else max(sides, 22), yaw)

    def leaf_at(self, at, out, size, mats):
        """A rounded, heart-like leaf folded along its middle, hanging a little downward."""
        rng = self.rng
        out = Vector(out).normalized()
        tilt = Vector((rng.uniform(-1, 1), rng.uniform(-1, 0.4), rng.uniform(-1, 1)))
        down = (tilt - out * tilt.dot(out)).normalized()
        side = out.cross(down)
        long, mat = size * 1.25, self.pick(mats)

        def spot(t, across, rise):
            return P(*(Vector(at) + down * long * t + side * long * across + out * long * rise))

        root, tip = spot(0, 0, 0), spot(1, 0, -0.12)
        middle = [spot(0.3, 0, 0.05), spot(0.66, 0, 0.03)]
        for way in (-1, 1):
            rim = [spot(-0.06, way * 0.24, 0.05), spot(0.2, way * 0.44, 0.10), spot(0.58, way * 0.34, 0.06)]
            faces = [[root, rim[0], rim[1], middle[0]], [middle[0], rim[1], rim[2], middle[1]], [middle[1], rim[2], tip]]
            for face in faces:
                self.c.face(face if way > 0 else face[::-1], mat)

    # Soft things.

    at = staticmethod(P)

    def cloth(self, spots, mats):
        """A grid of points as one smooth cloth. `mats` may be a function of the row and column."""
        for i in range(len(spots) - 1):
            for j in range(len(spots[0]) - 1):
                mat = mats(i, j) if callable(mats) else mats
                self.c.face([spots[i][j], spots[i][j + 1], spots[i + 1][j + 1], spots[i + 1][j]], mat)

    def cushion(self, at, size, mat, square=0.42, crown=0.62, piping=None):
        """A stuffed seat, fullest in the middle. Lower `square` is squarer, lower `crown` flatter."""
        def bend(v, power):
            return math.copysign(abs(v) ** power, v)

        x, y, z = at
        w, h, d = (s / 2 for s in size)
        around, up = 32, 10
        spots = []
        for i in range(up + 1):
            lift = -math.pi / 2 + math.pi * i / up
            flat, high = bend(math.cos(lift), crown * 0.6), bend(math.sin(lift), crown)
            spots.append([P(x + w * flat * bend(math.cos(a), square), y + h * high, z + d * flat * bend(math.sin(a), square))
                          for a in (-math.tau * n / around for n in range(around + 1))])
        self.cloth(spots, mat)
        if piping:
            seam = [(x + w * 1.0 * bend(math.cos(a), square), y, z + d * 1.0 * bend(math.sin(a), square))
                    for a in (math.tau * n / around for n in range(around + 1))]
            self.path(seam, [0.0095] * len(seam), piping, 5)

    def pillow(self, at, size, mat, yaw=0.0, lean=0.0, roll=0.0, trim=None):
        """A scatter cushion with drawn-out corners, its broad side toward +Z."""
        w, h, d = size
        n = 9

        def build():
            for face in (1, -1):
                spots = []
                for i in range(n + 1):
                    v = i / n * 2 - 1
                    row = []
                    for j in range(n + 1):
                        u = j / n * 2 - 1
                        full = ((1 - u ** 4) * (1 - v ** 4)) ** 0.55
                        pull = 1 - 0.09 * (1 - v * v) * abs(u) ** 3, 1 - 0.09 * (1 - u * u) * abs(v) ** 3
                        row.append(P(u * w / 2 * pull[0], v * h / 2 * pull[1], face * full * d / 2))
                    spots.append(row if face > 0 else row[::-1])
                self.cloth(spots, mat)
            if trim:
                ring = []
                for u, v in [(-1 + i / 4, -1) for i in range(8)] + [(1, -1 + i / 4) for i in range(8)] + [
                        (1 - i / 4, 1) for i in range(8)] + [(-1, 1 - i / 4) for i in range(9)]:
                    ring.append((u * w / 2 * (1 - 0.09 * (1 - v * v)), v * h / 2 * (1 - 0.09 * (1 - u * u)), 0))
                self.path(ring, [0.008] * len(ring), trim, 5)

        def tipped():
            mark = len(self.c.points)
            build()
            spin = Matrix.Rotation(-roll, 3, "Y")
            for i in range(mark, len(self.c.points)):
                self.c.points[i] = tuple(spin @ Vector(self.c.points[i]))

        turned(self, at, tipped, yaw, lean)


def finish(piece, edges):
    """Rounds the shading, then paints shade into the corners and a paler line along the edges."""
    mesh = piece.data
    form = bmesh.new()
    form.from_mesh(mesh)
    pale = form.faces.layers.int.new("edge")
    form.faces.ensure_lookup_table()
    for index in edges:
        form.faces[index][pale] = 1
    bmesh.ops.remove_doubles(form, verts=form.verts, dist=0.00002)
    for face in form.faces:
        face.smooth = True
    for edge in form.edges:
        if len(edge.link_faces) == 2:
            edge.smooth = edge.calc_face_angle(0.0) < 0.98
    form.normal_update()
    tree = BVHTree.FromBMesh(form)
    grounded = min(v.co.z for v in form.verts) > -0.01
    rays = []
    for i in range(20):
        z = 1 - (i + 0.5) / 20 * 0.96
        rays.append(Vector((math.sqrt(1 - z * z) * math.cos(i * 2.4), math.sqrt(1 - z * z) * math.sin(i * 2.4), z)))
    paint = form.loops.layers.float_color.new("Shade")
    known = {}
    for face in form.faces:
        for loop in face.loops:
            vertex = loop.vert
            normal = face.normal if not face.normal.dot(vertex.normal) > 0.55 else vertex.normal
            key = (vertex.index, tuple(round(v, 1) for v in normal))
            if key not in known:
                turn = Vector((0, 0, 1)).rotation_difference(normal).to_matrix()
                start = vertex.co.lerp(face.calc_center_median(), 0.04) + normal * 0.004
                shut = 0.0
                for ray in rays:
                    way = turn @ ray
                    far = 0.34
                    hit = tree.ray_cast(start, way, far)[3]
                    if grounded and way.z < 0 and -start.z / way.z < far:
                        hit = min(hit or far, max(0.0, -start.z / way.z))
                    if hit is not None:
                        shut += (1 - hit / far) ** 0.6
                known[key] = shut / len(rays)
            open_ = max(0.0, 1 - known[key] * 1.35)
            light = 0.40 + 0.50 * open_
            if face[pale]:
                light = min(1.0, light * 1.14)
            # Shade leans warm, as in the reference.
            loop[paint] = (light, light * (0.93 + 0.07 * open_), light * (0.88 + 0.12 * open_), 1)
    form.to_mesh(mesh)
    form.free()
    mesh.color_attributes.active_color_index = 0
    mesh.color_attributes.render_color_index = 0
    weigh = piece.modifiers.new("Weigh", "WEIGHTED_NORMAL")
    weigh.keep_sharp = True


def box(k, at, size, mats, bevel=0.02, yaw=0.0, roll=0.0, pitch=0.0):
    k.block(at, size, mats, bevel, yaw=yaw, roll=roll, pitch=pitch)


def turned(k, at, build, yaw=0.0, lean=0.0):
    """Builds at the origin, leans it back by `lean`, turns it to `yaw` and stands it at `at`."""
    mark = len(k.c.points)
    build()
    turn = Matrix.Rotation(yaw, 3, "Z") @ Matrix.Rotation(-lean, 3, "X")
    for i in range(mark, len(k.c.points)):
        k.c.points[i] = tuple(turn @ Vector(k.c.points[i]) + P(*at))


def splayed(k, xs, zs, height, mats, spread=0.05):
    """Tapered legs that lean outward."""
    for x in xs:
        for z in zs:
            foot = (x + math.copysign(spread, x), 0, z + math.copysign(spread * 0.6, z))
            k.rod(foot, (x, height, z), 0.018, mats, 7, 0.032)


def picture(k, at, wide, rows, paints):
    """Pixels facing +Z about `at`: a letter for each, `.` for none."""
    cell = wide / len(rows[0])
    for r, row in enumerate(rows):
        top = at[1] + (len(rows) / 2 - r) * cell
        start = 0
        while start < len(row):
            end = start
            while end < len(row) and row[end] == row[start]:
                end += 1
            if row[start] != ".":
                x0 = at[0] + (start - len(row) / 2) * cell
                x1 = at[0] + (end - len(row) / 2) * cell
                k.c.face([P(x0, top - cell, at[2]), P(x1, top - cell, at[2]),
                          P(x1, top, at[2]), P(x0, top, at[2])], paints[row[start]])
            start = end


def disc(k, at, radius, mat, thick=0.012, sides=20):
    """A flat round thing facing +Z."""
    x, y, z = at
    k.rod((x, y, z), (x, y, z + thick), radius, mat, sides)


def sleeve(k, at, size, i, yaw=0.0):
    """A record sleeve facing +Z, each a different old-fashioned pattern."""
    x, y, z = at
    paints = [k.orange, k.teal[1], k.mustard, k.cream, k.red[1], k.brown]
    back, front, third = (paints[(i + n) % 6] for n in (0, 2, 3))

    def build():
        box(k, (0, 0, 0), (size, size, 0.014), back, 0.003)
        if i % 3 == 0:
            for step, mat in ((0.38, front), (0.27, third), (0.15, back)):
                disc(k, (0, -size * 0.06, 0.006), size * step, mat, 0.004 + (0.4 - step) * 0.02, 16)
        elif i % 3 == 1:
            for n in range(4):
                box(k, ((n - 1.5) * size * 0.2, 0, 0.009), (size * 0.1, size * 0.8, 0.006),
                    front if n % 2 else third, 0.001)
        else:
            box(k, (0, 0, 0.009), (size * 0.5, size * 0.5, 0.006), front, 0.001, roll=math.pi / 4)
            disc(k, (0, 0, 0.012), size * 0.14, third, 0.004, 12)

    turned(k, (x, y, z), build, yaw)


# ---------------------------------------------------------------------------
# Gadgets.


SUNSET = (
    "aaaaaaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaaaaaa",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbsssbbbbbbbbb",
    "cccccccsssssccccpccc",
    "ccccccsssssssccpppcc",
    "ddddddsssssssddddpdd",
    "ddddddsssssssddddpdd",
    "mmmddmmmmmmmmmmddpdm",
    "mmmmmmmmmmmmmmmmmpmm",
    "wwwwwwwsswsswwwwwpww",
    "wwwwwwwwsssswwwppppp",
    "wwwwwwwwwsswwppppppp",
)


def console_tv(k):
    """2 by 1: a set in a walnut cabinet, with rabbit ears."""
    splayed(k, (-0.6, 0.6), (-0.18, 0.14), 0.2, k.timber[1])
    box(k, (0, 0.55, -0.04), (1.52, 0.72, 0.54), k.timber[0], 0.04)
    box(k, (0, 0.55, 0.225), (1.44, 0.64, 0.02), k.plank[1], 0.012)
    box(k, (-0.22, 0.56, 0.235), (0.92, 0.6, 0.04), k.brass, 0.05)
    box(k, (-0.22, 0.56, 0.25), (0.87, 0.55, 0.04), k.black, 0.05)
    box(k, (-0.22, 0.56, 0.262), (0.78, 0.5, 0.036), glow("Tube", "3B2A44", 0.5), 0.05)
    picture(k, (-0.22, 0.56, 0.283), 0.7, SUNSET, {
        "a": glow("Screen dusk", "4F3E78", 1.2), "b": glow("Screen rose", "B0507A", 1.3),
        "c": glow("Screen coral", "E8784E", 1.4), "d": glow("Screen gold", "F6B458", 1.5),
        "s": glow("Screen sun", "FFE9A6", 2.2), "m": glow("Screen hills", "3A2E5C", 0.9),
        "w": glow("Screen water", "7A4C86", 1.0), "p": glow("Screen palm", "1A1626", 0.3)})
    # The dials, over a cloth-fronted speaker.
    for y in (0.75, 0.6):
        disc(k, (0.5, y, 0.235), 0.062, k.brass, 0.012)
        disc(k, (0.5, y, 0.245), 0.044, k.brown, 0.03, 12)
        box(k, (0.5, y, 0.28), (0.014, 0.07, 0.014), k.cream, 0.003, roll=y * 9)
    box(k, (0.5, 0.39, 0.237), (0.3, 0.24, 0.012), k.rattan, 0.004)
    for i in range(6):
        box(k, (0.395 + i * 0.042, 0.39, 0.246), (0.012, 0.22, 0.012), k.timber[1], 0.002)
    # A lace mat, the aerial and a small fern.
    box(k, (0.1, 0.914, -0.04), (0.56, 0.008, 0.36), k.cream, 0.002)
    k.lathe((0.1, 0.916, -0.06), [(0, 0.09), (0.03, 0.085), (0.055, 0.03)], k.black, 14)
    for side in (-1, 1):
        k.rod((0.1 + side * 0.02, 0.96, -0.06), (0.1 + side * 0.34, 1.5, -0.12), 0.007, k.chrome, 5)
        k.blob((0.1 + side * 0.34, 1.5, -0.12), (0.015,) * 3, k.chrome, 1, 0)
    k.lathe((-0.52, 0.91, -0.04), [(0, 0.06), (0.1, 0.085)], k.orange, 12)
    for i in range(26):
        a = i * 2.4
        k.leaf_at((-0.52 + math.sin(a) * 0.06, 1.05 + (i % 5) * 0.02, -0.04 + math.cos(a) * 0.06),
                  (math.sin(a), 0.5, math.cos(a)), 0.09, k.leaf)


def game_console(k):
    """Small: a cartridge console with two pads."""
    box(k, (0, 0.045, -0.1), (0.4, 0.08, 0.26), k.grey, 0.02)
    box(k, (0, 0.09, -0.1), (0.3, 0.03, 0.2), k.black, 0.012)
    box(k, (0, 0.14, -0.13), (0.17, 0.12, 0.035), k.beige, 0.006)
    box(k, (0, 0.15, -0.11), (0.13, 0.07, 0.006), k.orange, 0.001)
    for x, mat in ((-0.13, k.red[0]), (0.13, k.teal[1])):
        box(k, (x, 0.088, 0.0), (0.05, 0.014, 0.03), mat, 0.004)
    disc(k, (0.0, 0.05, 0.03), 0.008, glow("Red lamp", "FF4030", 2.5), 0.006, 8)
    for side in (-1, 1):
        x, z, yaw = side * 0.24, 0.24, side * -0.35

        def pad():
            box(k, (0, 0.025, 0), (0.2, 0.03, 0.1), k.beige, 0.014)
            box(k, (-0.055, 0.043, 0), (0.05, 0.01, 0.016), k.black, 0.002)
            box(k, (-0.055, 0.043, 0), (0.016, 0.01, 0.05), k.black, 0.002)
            for dx in (0.04, 0.07):
                k.lathe((dx, 0.04, 0.02 - (dx - 0.04)), [(0, 0.012), (0.01, 0.011)], k.red[1], 8)

        turned(k, (x, 0, z), pad, yaw)
        k.path([(side * 0.1, 0.03, 0.03), (side * 0.1, 0.01, 0.1), (side * 0.2, 0.01, 0.12),
                (x, 0.02, z - 0.05)], [0.006] * 4, k.black, 5)


DESKTOP = (
    "kkkkkkkkkkkkkkkkkk",
    "kykkkkbbbbbbbbbbkk",
    "kkkkkkbwwwwwwwwbkk",
    "kykkkkbwggwwggwbkk",
    "kkkkkkbwwgggwwwbkk",
    "kykkkkbwwwgwwwwbkk",
    "kkkkkkbwoogoowwbkk",
    "kkkkkkbwoooowwwbkk",
    "kkkkkkbbbbbbbbbbkk",
    "kkkkkkkkkkkkkkkkkk",
    "ttttttttttttttttty",
)


def computer_desk(k):
    """2 by 1: a beige desktop computer on its own desk."""
    box(k, (0, 0.74, 0), (1.82, 0.06, 0.82), k.plank[2], 0.02)
    for x in (-0.84, 0.84):
        box(k, (x, 0.36, -0.02), (0.06, 0.72, 0.7), k.timber[0], 0.012)
    box(k, (0, 0.5, -0.35), (1.64, 0.42, 0.03), k.plank[1], 0.006)
    box(k, (0.6, 0.38, 0), (0.42, 0.66, 0.66), k.plank[0], 0.012)
    for y in (0.18, 0.39, 0.6):
        box(k, (0.6, y, 0.34), (0.37, 0.18, 0.025), k.plank[2], 0.008)
        box(k, (0.6, y, 0.36), (0.12, 0.022, 0.018), k.brass, 0.004)
    # The monitor, deep behind and on a swivel foot.
    k.lathe((-0.14, 0.77, -0.08), [(0, 0.17), (0.025, 0.16), (0.05, 0.08)], k.putty, 16)

    def monitor():
        box(k, (0, 0.23, 0.05), (0.56, 0.46, 0.2), k.beige, 0.035)
        box(k, (0, 0.23, -0.13), (0.44, 0.36, 0.22), k.putty, 0.07)
        box(k, (0, 0.245, 0.146), (0.47, 0.36, 0.02), k.black, 0.03)
        box(k, (0, 0.245, 0.15), (0.43, 0.32, 0.02), glow("Computer tube", "1E5F62", 0.9), 0.03)
        picture(k, (0, 0.247, 0.163), 0.41, DESKTOP, {
            "k": glow("Computer teal", "2B8A88", 1.0), "b": glow("Computer blue", "2A4AA8", 1.0),
            "w": glow("Computer white", "F2EFE0", 1.25), "g": glow("Computer leaf", "4E9A45", 1.0),
            "o": glow("Computer clay", "C4703A", 1.0), "y": glow("Computer yellow", "F0D060", 1.2),
            "t": glow("Computer grey", "B8B8B0", 0.9)})
        for i in range(3):
            disc(k, (0.13 + i * 0.035, 0.035, 0.148), 0.009, k.grey, 0.01, 8)
        disc(k, (0.235, 0.035, 0.148), 0.008, glow("Green lamp", "6CFF6A", 2.5), 0.01, 8)
        # Notes stuck to the case.
        box(k, (-0.29, 0.34, 0.08), (0.006, 0.07, 0.07), k.mustard, 0.001)
        box(k, (0.245, 0.4, 0.154), (0.06, 0.06, 0.004), k.bloom[0], 0.001, roll=0.12)

    turned(k, (-0.14, 0.82, -0.1), monitor, lean=0.06)
    # The tower, with a disk half out.
    box(k, (0.42, 1.0, -0.1), (0.21, 0.46, 0.46), k.beige, 0.018)
    for y, h in ((1.16, 0.05), (1.095, 0.05), (1.02, 0.034)):
        box(k, (0.42, y, 0.132), (0.17, h, 0.012), k.putty, 0.004)
    box(k, (0.42, 1.02, 0.146), (0.1, 0.01, 0.05), k.teal[0], 0.002)
    for i in range(5):
        box(k, (0.42, 0.83 + i * 0.022, 0.132), (0.14, 0.008, 0.008), k.grey, 0.001)
    disc(k, (0.37, 0.965, 0.13), 0.014, k.grey, 0.012, 10)
    disc(k, (0.46, 0.965, 0.13), 0.008, glow("Green lamp", "6CFF6A", 2.5), 0.01, 8)

    def keyboard():
        box(k, (0, 0.015, 0), (0.48, 0.03, 0.17), k.beige, 0.01)
        for row in range(4):
            for col in range(12):
                box(k, (-0.198 + col * 0.036, 0.036, -0.052 + row * 0.036), (0.03, 0.014, 0.03),
                    k.putty if col in (0, 11) or row == 0 else k.cream, 0.004)

    turned(k, (-0.16, 0.77, 0.25), keyboard)
    box(k, (0.27, 0.774, 0.25), (0.22, 0.008, 0.2), k.teal[1], 0.002)
    k.blob((0.27, 0.79, 0.25), (0.033, 0.02, 0.05), k.beige, 2, 0)
    k.path([(0.27, 0.785, 0.2), (0.24, 0.78, 0.12), (0.3, 0.78, 0.05)], [0.005] * 3, k.putty, 5)
    # Floppy disks, a mug of pencils and a stack of manuals.
    for i, mat in enumerate((k.black, k.teal[0], k.red[0], k.black)):
        box(k, (0.7, 0.776 + i * 0.01, 0.2), (0.1, 0.008, 0.1), mat, 0.001, yaw=i * 0.35)
    box(k, (0.7, 0.812, 0.18), (0.05, 0.002, 0.03), k.cream, 0.0005, yaw=1.05)
    k.lathe((-0.72, 0.77, 0.2), [(0, 0.045), (0.1, 0.05)], k.orange, 12)
    for i, mat in enumerate((k.mustard, k.red[0], k.teal[0])):
        a = i * 2.1
        k.rod((-0.72, 0.8, 0.2), (-0.72 + math.sin(a) * 0.05, 0.96, 0.2 + math.cos(a) * 0.04),
              0.008, mat, 6)
    for i, mat in enumerate((k.red[1], k.cream, k.teal[1], k.mustard)):
        box(k, (-0.68, 0.79 + i * 0.042, -0.16), (0.3, 0.036, 0.22), mat, 0.005, yaw=(i % 3 - 1) * 0.1)


def hifi(k):
    """2 by 1: a record player and amplifier on a long sideboard, sleeves below."""
    splayed(k, (-0.74, 0.74), (-0.2, 0.18), 0.18, k.timber[1])
    box(k, (0, 0.2, 0), (1.8, 0.04, 0.58), k.timber[0], 0.012)
    box(k, (0, 0.62, 0), (1.84, 0.045, 0.62), k.timber[0], 0.015)
    box(k, (0, 0.41, -0.27), (1.76, 0.38, 0.02), k.timber[1], 0.004)
    for x in (-0.88, -0.34, 0.34, 0.88):
        box(k, (x, 0.41, 0), (0.035, 0.4, 0.56), k.timber[0], 0.006)
    # Speakers behind cloth at both ends, sleeves in the open middle.
    for side in (-1, 1):
        x = side * 0.61
        box(k, (x, 0.41, 0.25), (0.5, 0.37, 0.03), k.brown, 0.008)
        disc(k, (x, 0.37, 0.262), 0.12, k.black, 0.012)
        disc(k, (x, 0.37, 0.27), 0.09, k.grey, 0.01)
        disc(k, (x, 0.37, 0.276), 0.035, k.brass, 0.014, 12)
        disc(k, (x, 0.535, 0.262), 0.035, k.grey, 0.014, 12)
    x = -0.31
    while x < 0.29:
        w = k.rng.uniform(0.012, 0.022)
        tall = k.rng.uniform(0.3, 0.33)
        box(k, (x + w / 2, 0.22 + tall / 2, 0.02), (w, tall, 0.33),
            k.pick([k.orange, k.teal[0], k.mustard, k.cream, k.red[1], k.brown, k.teal[2]]), 0.002)
        x += w + 0.003
    # The turntable with a record on, its lid up.
    box(k, (-0.42, 0.69, 0.0), (0.58, 0.09, 0.44), k.plank[0], 0.012)
    box(k, (-0.42, 0.739, 0.0), (0.54, 0.012, 0.4), k.black, 0.004)
    k.lathe((-0.48, 0.744, 0.0), [(0, 0.175), (0.02, 0.175)], k.chrome, 28)
    k.lathe((-0.48, 0.765, 0.0), [(0, 0.168), (0.006, 0.166)], k.vinyl, 28)
    for r in (0.145, 0.115, 0.085):
        k.lathe((-0.48, 0.7712, 0.0), [(0, r), (0.0008, r - 0.004)], [k.grey], 28)
        k.lathe((-0.48, 0.772, 0.0), [(0, r - 0.006), (0.0008, r - 0.008)], [k.vinyl], 28)
    k.lathe((-0.48, 0.773, 0.0), [(0, 0.056), (0.0015, 0.055)], k.orange, 20)
    k.lathe((-0.48, 0.774, 0.0), [(0, 0.008), (0.02, 0.005)], k.chrome, 8)
    k.lathe((-0.21, 0.745, -0.13), [(0, 0.035), (0.045, 0.03)], k.chrome, 12)
    k.path([(-0.21, 0.8, -0.13), (-0.215, 0.8, 0.02), (-0.33, 0.79, 0.09)], [0.008] * 3, k.chrome, 6)
    box(k, (-0.345, 0.784, 0.098), (0.045, 0.018, 0.026), k.cream, 0.004, yaw=0.6)
    for x in (-0.21, -0.25):
        k.lathe((x, 0.745, 0.15), [(0, 0.013), (0.016, 0.012)], k.chrome, 10)

    def lid():
        smoke = material("Smoked lid", "6E5A48", 0.15)
        for x in (-0.28, 0.28):
            box(k, (x, 0.2, 0), (0.014, 0.4, 0.09), smoke, 0.004)
        for y in (0.006, 0.4):
            box(k, (0, y, 0), (0.57, 0.014, 0.09), smoke, 0.004)
        box(k, (0, 0.2, -0.04), (0.56, 0.4, 0.01), smoke, 0.003)

    turned(k, (-0.42, 0.74, -0.2), lid, lean=0.3)
    # The amplifier: lit meters, a row of knobs, and a sleeve stood against the wall.
    box(k, (0.3, 0.72, -0.02), (0.52, 0.15, 0.36), k.plank[0], 0.012)
    box(k, (0.3, 0.72, 0.165), (0.48, 0.12, 0.012), k.chrome, 0.004)
    lit = glow("Meter", "FFD78A", 1.6)
    for x in (0.14, 0.27):
        box(k, (x, 0.74, 0.172), (0.11, 0.055, 0.01), lit, 0.003)
        box(k, (x + 0.01, 0.738, 0.179), (0.005, 0.045, 0.004), k.black, 0.001, roll=0.5)
    for i, x in enumerate((0.38, 0.44, 0.5)):
        disc(k, (x, 0.74, 0.17), 0.024 if i == 2 else 0.017, k.black, 0.03, 12)
    for i in range(7):
        box(k, (0.12 + i * 0.035, 0.688, 0.174), (0.018, 0.014, 0.014), k.black, 0.003)

    def against():
        sleeve(k, (0, 0.16, 0), 0.32, 0)

    turned(k, (0.72, 0.645, -0.12), against, lean=0.22)


def record_crate(k):
    """Small: a crate of records to flick through."""
    for z in (-0.17, 0.17):
        for y in (0.07, 0.18):
            box(k, (0, y, z), (0.44, 0.085, 0.022), k.plank, 0.006)
    for x in (-0.21, 0.21):
        for y in (0.07, 0.18):
            box(k, (x, y, 0), (0.022, 0.085, 0.34), k.plank, 0.006)
        for z in (-0.15, 0.15):
            box(k, (x * 0.93, 0.12, z), (0.03, 0.24, 0.03), k.timber, 0.005)
    box(k, (0, 0.02, 0), (0.42, 0.02, 0.34), k.timber[1], 0.004)
    for i in range(9):
        lean = 0.12 + (0.22 if i > 6 else 0) + k.rng.uniform(-0.03, 0.03)
        turned(k, (k.rng.uniform(-0.012, 0.012), 0.03, -0.12 + i * 0.029),
               lambda i=i: sleeve(k, (0, 0.17, 0), 0.34, i), lean=lean)


def boombox(k):
    """Small: a big stereo with a handle, its aerial up."""
    box(k, (0, 0.17, 0), (0.72, 0.31, 0.18), k.chrome, 0.025)
    box(k, (0, 0.17, 0.086), (0.68, 0.27, 0.016), k.black, 0.012)
    for side in (-1, 1):
        x = side * 0.225
        disc(k, (x, 0.145, 0.09), 0.103, k.chrome, 0.014)
        disc(k, (x, 0.145, 0.1), 0.088, k.grey, 0.01)
        disc(k, (x, 0.145, 0.108), 0.06, k.black, 0.008)
        disc(k, (x, 0.145, 0.112), 0.028, k.chrome, 0.012, 12)
        disc(k, (x + side * 0.07, 0.27, 0.09), 0.022, k.chrome, 0.012, 10)
        box(k, (side * 0.3, 0.36, 0), (0.03, 0.09, 0.03), k.black, 0.006)
    # The cassette, seen through its door, under a tuning scale.
    box(k, (0, 0.13, 0.096), (0.18, 0.11, 0.012), k.grey, 0.006)
    box(k, (0, 0.13, 0.103), (0.14, 0.075, 0.008), k.orange, 0.004)
    for x in (-0.03, 0.03):
        disc(k, (x, 0.128, 0.106), 0.014, k.cream, 0.004, 10)
    box(k, (0, 0.265, 0.096), (0.3, 0.04, 0.01), glow("Tuner", "FFC46A", 1.5), 0.003)
    box(k, (0.04, 0.265, 0.103), (0.006, 0.04, 0.004), k.red[1], 0.001)
    for i in range(6):
        box(k, (-0.075 + i * 0.03, 0.05, 0.1), (0.024, 0.022, 0.02), k.chrome, 0.004)
    box(k, (0, 0.4, 0), (0.63, 0.032, 0.036), k.black, 0.012)
    k.rod((0.2, 0.32, -0.06), (0.36, 0.74, -0.09), 0.005, k.chrome, 5)


INVADERS = (
    "................",
    "..r..r....y..y..",
    "...rr......yy...",
    "..rrrr....yyyy..",
    ".r.rr.r..y.yy.y.",
    "................",
    "..g..g....r..r..",
    "...gg......rr...",
    "..gggg....rrrr..",
    ".g.gg.g..r.rr.r.",
    "................",
    ".......w........",
    ".......w........",
    "................",
    "..cc...c....cc..",
    "..cc..ccc...cc..",
    ".....ccccc......",
)


def arcade(k):
    """1 by 1, 1.86 tall: an upright cabinet."""
    side = [(-0.34, 0.06), (0.32, 0.06), (0.32, 0.78), (0.42, 0.9), (0.42, 0.98), (0.12, 1.08),
            (0.02, 1.5), (0.3, 1.6), (0.3, 1.86), (-0.34, 1.86)]
    for x in (-0.36, 0.36):
        faces = []
        for edge in (x - 0.025, x + 0.025):
            faces.append([P(edge, y, z) for z, y in side])
        # Not convex, so the two outlines are closed with quads by hand.
        inner, outer = faces
        k.c.face(outer if x > 0 else inner[::-1], k.teal[1])
        k.c.face(inner[::-1] if x > 0 else outer, k.teal[1])
        for i in range(len(side)):
            j = (i + 1) % len(side)
            k.c.face([inner[i], outer[i], outer[j], inner[j]], k.mustard)
        # A painted sunburst on the side that shows.
        for n, mat in enumerate((k.orange, k.mustard, k.red[1])):
            box(k, (x + math.copysign(0.027, x), 0.36 + n * 0.12, -0.02), (0.006, 0.07, 0.6), mat,
                0.001, pitch=0.35)
    box(k, (0, 0.04, -0.02), (0.72, 0.08, 0.6), k.black, 0.01)
    box(k, (0, 0.96, -0.31), (0.68, 1.78, 0.03), k.black, 0.006)
    box(k, (0, 0.44, 0.29), (0.68, 0.72, 0.03), k.black, 0.006)
    box(k, (0, 1.85, -0.02), (0.68, 0.03, 0.62), k.black, 0.006)
    # The coin door.
    box(k, (0, 0.36, 0.308), (0.32, 0.34, 0.012), k.grey, 0.006)
    for x in (-0.07, 0.07):
        box(k, (x, 0.42, 0.317), (0.07, 0.1, 0.012), k.black, 0.004)
        box(k, (x, 0.44, 0.325), (0.02, 0.035, 0.006), glow("Coin slot", "FF6A3A", 2.0), 0.001)
    # Stick and buttons on a sloped board.
    box(k, (0, 0.95, 0.25), (0.68, 0.04, 0.34), k.black, 0.008, pitch=-0.32)
    k.rod((-0.16, 0.96, 0.26), (-0.16, 1.06, 0.29), 0.01, k.chrome, 7)
    k.blob((-0.16, 1.08, 0.295), (0.032,) * 3, k.red[1], 2, 0)
    for i, mat in enumerate((k.mustard, k.red[1], k.cream, k.teal[2])):
        k.lathe((0.03 + (i % 2) * 0.09 + (i // 2) * 0.09, 0.965 - (i % 2) * 0.012, 0.26 + (i % 2) * 0.04),
                [(0, 0.03), (0.018, 0.026)], mat, 12)
    for step in range(2):
        box(k, (-0.27 + step * 0.54, 0.975, 0.2), (0.04, 0.012, 0.04), k.cream, 0.004)

    def screen():
        box(k, (0, 0.22, -0.01), (0.66, 0.46, 0.02), k.black, 0.004)
        box(k, (0, 0.22, 0.002), (0.46, 0.44, 0.02), glow("Arcade tube", "14123A", 0.7), 0.02)
        picture(k, (0, 0.22, 0.014), 0.4, INVADERS, {
            "r": glow("Pixel red", "FF5A4A", 2.0), "y": glow("Pixel yellow", "FFD85A", 2.0),
            "g": glow("Pixel green", "7CF07A", 2.0), "w": glow("Pixel white", "FFFFFF", 2.0),
            "c": glow("Pixel cyan", "6AD8F0", 2.0)})

    turned(k, (0, 1.07, 0.1), screen, lean=0.23)
    # The lit sign over it: a rising sun in stripes.
    box(k, (0, 1.73, 0.285), (0.67, 0.22, 0.02), glow("Marquee", "F08A3C", 1.5), 0.006)
    for n, (w, h) in enumerate(((0.62, 0.02), (0.5, 0.018), (0.38, 0.016))):
        box(k, (0, 1.65 + n * 0.03, 0.298), (w, h, 0.006), glow("Marquee red", "C23A3A", 1.2), 0.001)
    for i in range(7):
        a = math.pi * (i + 0.5) / 7
        k.rod((math.cos(a) * 0.07, 1.735 + math.sin(a) * 0.02, 0.298),
              (math.cos(a) * 0.2, 1.735 + math.sin(a) * 0.09, 0.298), 0.008,
              glow("Marquee cream", "FFE8B0", 1.8), 5)


def jukebox(k):
    """1 by 1, 1.55 tall: arched tubes of light round a window of records."""
    box(k, (0, 0.08, -0.02), (0.82, 0.16, 0.56), k.timber[1], 0.03)
    box(k, (0, 0.56, -0.02), (0.78, 0.84, 0.5), k.timber[0], 0.04)
    k.rod((0, 0.98, -0.27), (0, 0.98, 0.23), 0.39, k.timber[0], 28)
    rings = (("Tube rose", "FF7A6A", 0.345), ("Tube amber", "FFB84A", 0.3), ("Tube mint", "8AE0B0", 0.255))
    for name, paint, radius in rings:
        lit = glow(name, paint, 1.8)
        arch = [(math.cos(a) * radius, 0.98 + math.sin(a) * radius, 0.235)
                for a in (math.pi * i / 14 for i in range(15))]
        k.path([(radius, 0.24, 0.235), *arch, (-radius, 0.24, 0.235)], [0.02] * 17, lit, 7)
    disc(k, (0, 0.98, 0.225), 0.23, glow("Jukebox window", "6A3A22", 0.8), 0.012, 24)
    for i in range(5):
        x = -0.12 + i * 0.06
        k.rod((x, 1.0, 0.24), (x + 0.012, 1.0, 0.24), 0.1 - abs(i - 2) * 0.012, k.vinyl, 18)
        k.rod((x - 0.002, 1.0, 0.24), (x + 0.014, 1.0, 0.24), 0.035, k.orange, 12)
    box(k, (0, 0.8, 0.245), (0.42, 0.09, 0.03), k.chrome, 0.01)
    for i in range(8):
        box(k, (-0.168 + i * 0.048, 0.8, 0.263), (0.034, 0.05, 0.014), k.cream if i % 2 else k.red[1], 0.004)
    # The speaker grille: chrome bars fanned over cloth.
    box(k, (0, 0.46, 0.235), (0.44, 0.44, 0.02), k.red[0], 0.02)
    for i in range(-2, 3):
        k.rod((i * 0.035, 0.27, 0.25), (i * 0.085, 0.65, 0.25), 0.009, k.chrome, 6)
    for y in (0.38, 0.52):
        box(k, (0, y, 0.25), (0.42, 0.014, 0.014), k.chrome, 0.003)
    k.blob((0, 1.4, 0.1), (0.07, 0.05, 0.05), k.brass, 2, 0)


def lava_lamp(k):
    """Small: a brass foot and cap round a glowing bottle."""
    k.lathe((0, 0, 0), [(0, 0.1), (0.02, 0.1), (0.12, 0.05), (0.18, 0.075)], k.brass, 18)
    liquid = glow("Lava bottle", "E0503A", 0.9)
    k.lathe((0, 0.18, 0), [(0, 0.075), (0.1, 0.082), (0.3, 0.045)], liquid, 18)
    k.lathe((0, 0.48, 0), [(0, 0.047), (0.08, 0.028), (0.085, 0.01)], k.brass, 18)
    wax = glow("Lava wax", "FFC24A", 2.2)
    for x, y, z, r in ((0.045, 0.23, 0.05, 0.038), (-0.04, 0.3, 0.054, 0.03), (0.03, 0.36, 0.045, 0.024),
                       (-0.01, 0.42, 0.042, 0.018), (-0.05, 0.22, -0.02, 0.034), (0.06, 0.3, -0.01, 0.026)):
        k.blob((x, y, z), (r, r * 1.2, r), wax, 2, 0)


def arc_lamp(k):
    """1 by 1: a brass arm that reaches out over a sofa on its +X side."""
    k.lathe((-0.2, 0, 0), [(0, 0.2), (0.06, 0.2), (0.08, 0.17)], k.stone[3], 22)
    points = [(-0.2, 0.06, 0), (-0.21, 0.7, 0)]
    points += [(0.29 - 0.5 * math.cos(a), 1.3 + 0.52 * math.sin(a), 0)
               for a in (math.pi * 0.86 * i / 10 for i in range(11))]
    k.path(points, [0.016] * len(points), k.brass, 8)
    x, y, _ = points[-1]
    k.rod((x, y, 0), (x, y - 0.06, 0), 0.02, k.brass, 8)
    k.lathe((x, y - 0.24, 0), [(0, 0.2), (0.07, 0.185), (0.14, 0.12), (0.18, 0.04)], k.orange, 22)
    k.lathe((x, y - 0.245, 0), [(0, 0.185), (0.006, 0.185)], self_lit(), 22)
    k.blob((x, y - 0.25, 0), (0.075, 0.065, 0.075), k.warm, 2, 0)


def self_lit():
    return glow("Shade lining", "FFC06A", 1.4)


def mushroom_lamp(k):
    """Small: a glass toadstool, lit from inside."""
    k.lathe((0, 0, 0), [(0, 0.1), (0.02, 0.1), (0.06, 0.05), (0.22, 0.045), (0.25, 0.07)],
            glow("Mushroom stem", "FFDDA6", 0.9), 18)
    k.lathe((0, 0.22, 0), [(0, 0.15), (0.03, 0.19), (0.09, 0.18), (0.15, 0.125), (0.185, 0.05), (0.19, 0.01)],
            k.amber, 22)
    dots = glow("Mushroom dots", "FFE9BE", 1.9)
    for i in range(6):
        a = i * math.tau / 6 + 0.3
        k.blob((math.sin(a) * 0.165, 0.33, math.cos(a) * 0.165), (0.026, 0.022, 0.026), dots, 1, 0)


def rotary_phone(k):
    """Small: a dial telephone with its curly cord."""
    box(k, (0, 0.015, 0), (0.24, 0.03, 0.24), k.black, 0.008)

    def body():
        box(k, (0, 0.06, 0), (0.23, 0.09, 0.2), k.orange, 0.03)

    turned(k, (0, 0.02, 0.01), body, lean=0.12)
    box(k, (0, 0.13, -0.05), (0.15, 0.07, 0.1), k.orange, 0.02)

    def dial():
        disc(k, (0, 0, 0), 0.072, k.chrome, 0.01)
        disc(k, (0, 0, 0.008), 0.064, k.cream, 0.008)
        for i in range(10):
            a = 0.5 + i * 0.52
            disc(k, (math.cos(a) * 0.046, math.sin(a) * 0.046, 0.014), 0.009, k.black, 0.004, 8)
        disc(k, (0, 0, 0.014), 0.024, k.orange, 0.006, 12)

    turned(k, (0, 0.125, 0.055), dial, lean=0.85)
    k.path([(-0.15, 0.185, -0.05), (-0.08, 0.205, -0.05), (0.08, 0.205, -0.05), (0.15, 0.185, -0.05)],
           [0.02] * 4, k.orange, 8)
    for x in (-0.15, 0.15):
        k.lathe((x, 0.15, -0.05), [(0, 0.036), (0.04, 0.03)], k.orange, 12)
    coil = [(-0.15 - 0.05 * math.sin(i * 0.12) + 0.012 * math.cos(i * 1.6), 0.15 - i * 0.0034,
             -0.05 + i * 0.004 + 0.012 * math.sin(i * 1.6)) for i in range(40)]
    k.path(coil, [0.004] * 40, k.brown, 4)


# ---------------------------------------------------------------------------
# Furniture.


def retro_fridge(k):
    """1 by 1, 1.62 tall."""
    for x in (-0.28, 0.28):
        box(k, (x, 0.04, 0), (0.08, 0.08, 0.5), k.chrome, 0.012)
    box(k, (0, 0.84, -0.04), (0.78, 1.54, 0.6), k.mint, 0.11)
    box(k, (0, 0.6, 0.27), (0.74, 0.96, 0.07), k.mint, 0.03)
    box(k, (0, 1.33, 0.27), (0.74, 0.44, 0.07), k.mint, 0.03)
    for y, h in ((0.88, 0.26), (1.24, 0.16)):
        box(k, (-0.29, y, 0.335), (0.032, h, 0.03), k.chrome, 0.01)
    box(k, (0, 1.098, 0.3), (0.72, 0.014, 0.02), k.chrome, 0.003)
    box(k, (0.18, 1.44, 0.31), (0.2, 0.03, 0.012), k.chrome, 0.004)
    # Magnets, a snapshot and a shopping list.
    box(k, (0.1, 0.86, 0.308), (0.14, 0.18, 0.004), k.cream, 0.001, roll=0.06)
    box(k, (0.24, 0.72, 0.308), (0.1, 0.12, 0.004), k.beige, 0.001, roll=-0.1)
    box(k, (0.24, 0.73, 0.311), (0.08, 0.07, 0.004), k.teal[1], 0.001, roll=-0.1)
    for x, y, mat in ((0.1, 0.945, k.red[1]), (0.24, 0.775, k.mustard), (-0.05, 0.75, k.orange),
                      (-0.12, 0.66, k.teal[0]), (0.02, 0.62, k.bloom[0])):
        disc(k, (x, y, 0.306), 0.018, mat, 0.012, 10)
    box(k, (0.2, 1.625, -0.06), (0.26, 0.03, 0.24), k.rattan, 0.01)
    for i in range(5):
        k.blob((0.13 + (i % 3) * 0.07, 1.67, -0.12 + (i // 3) * 0.1), (0.045,) * 3, [k.orange, k.red[1]][i % 2], 1, 0.05)
    k.pot(-0.2, -0.06, 0.6, 1.6)


def bean_bag(k):
    """1 by 1: a slumped seat in corduroy."""
    # Rings of panels: low and wide in front, drawn up into a back behind.
    shape = [(0, 0.3), (0, 0.3), (0.025, 0.42), (0.12, 0.485), (0.25, 0.47), (0.38, 0.41), (0.51, 0.32), (0.63, 0.21), (0.7, 0.1), (0.715, 0.0), (0.715, 0.0)]
    sides, panels, spots = 48, 6, []
    for n in range(1, len(shape) - 2):
        for step in range(3):
            t = step / 3
            h, r = (0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)
                    for a, b, c, d in zip(*shape[n - 1 : n + 3]))
            h, r = max(0.0, h), max(0.0, r)
            loop = []
            for i in range(sides + 1):
                a = -math.tau * i / sides
                front = 0.5 + 0.5 * math.cos(a)
                rise = max(0.0, h - 0.17)
                full = r * (0.93 + 0.07 * abs(math.sin(a * panels / 2)) ** 0.5)
                loop.append(P(math.sin(-a) * full, h - rise * 1.3 * r * front ** 1.3, math.cos(a) * full - rise * 0.36))
            spots.append(loop)
    k.cloth(spots, lambda i, j: k.red[0] if j * panels // sides % 2 else k.mustard)
    k.blob((0, 0.7, -0.2), (0.05, 0.03, 0.05), k.brown, 2, 0)


def papasan(k):
    """1 by 1: a deep round cushion in a rattan bowl."""
    for y, r in ((0.03, 0.3), (0.3, 0.2)):
        ring = [(math.cos(a) * r, y, math.sin(a) * r) for a in (math.tau * i / 24 for i in range(25))]
        k.path(ring, [0.024] * 25, k.rattan, 8)
    for i in range(8):
        a = math.tau * i / 8
        k.rod((math.cos(a) * 0.3, 0.03, math.sin(a) * 0.3),
              (math.cos(a + 0.5) * 0.2, 0.3, math.sin(a + 0.5) * 0.2), 0.015, k.rattan, 8)

    def bowl():
        k.lathe((0, 0, 0), [(0, 0.14), (0.05, 0.3), (0.16, 0.44), (0.2, 0.46)], k.rattan, 32)
        rim = [(math.cos(a) * 0.46, 0.2, math.sin(a) * 0.46) for a in (math.tau * i / 32 for i in range(33))]
        k.path(rim, [0.026] * 33, k.plank[1], 8)
        # Eight pads drawn in to a button.
        around, spots = 48, []
        for r, h in ((0.44, 0.17), (0.47, 0.23), (0.44, 0.3), (0.36, 0.33), (0.25, 0.32), (0.13, 0.27), (0.04, 0.235), (0.0, 0.235)):
            spots.append([P(math.cos(a) * r, h + 0.035 * (abs(math.sin(a * 4)) ** 0.6 - 0.6) * min(1, r / 0.2), math.sin(a) * r)
                          for a in (-math.tau * i / around for i in range(around + 1))])
        k.cloth(spots, k.linen[0])
        k.blob((0, 0.245, 0), (0.035, 0.02, 0.035), k.red[0], 2, 0)
        k.pillow((0.08, 0.45, -0.2), (0.4, 0.36, 0.18), k.red[0], lean=0.75, yaw=0.1, trim=k.red[1])

    turned(k, (0, 0.33, 0), bowl, lean=-0.42)


def tank(k, half_x, half_z, low, high):
    """The frame, sand and stones of a tank. `aquarium.rs` pours the water and stocks it."""
    box(k, (0, low + 0.03, 0), (half_x * 2 - 0.02, 0.06, half_z * 2 - 0.02), k.sand, 0.004)
    for x in (-half_x, half_x):
        for z in (-half_z, half_z):
            box(k, (x, (low + high) / 2, z), (0.022, high - low + 0.03, 0.022), k.black, 0.003)
    for y, tall in ((low, 0.03), (high, 0.024)):
        for z in (-half_z, half_z):
            box(k, (0, y, z), (half_x * 2 + 0.03, tall, 0.026), k.black, 0.004)
        for x in (-half_x, half_x):
            box(k, (x, y, 0), (0.026, tall, half_z * 2 + 0.03), k.black, 0.004)
    # The lamp lies across the back, so the water shows from above.
    box(k, (0, high + 0.035, -half_z + 0.05), (half_x * 2, 0.05, 0.1), k.black, 0.012)
    box(k, (0, high + 0.008, -half_z + 0.05), (half_x * 1.8, 0.012, 0.06), glow("Tank lamp", "D8FFF4", 2.2), 0.003)
    count = round(half_x * 14)
    for i in range(count):
        x = (i + 0.5) / count * 2 - 1
        size = k.rng.uniform(0.018, 0.04)
        k.blob((x * half_x * 0.86, low + 0.065, k.rng.uniform(-0.7, 0.75) * half_z), (size, size * 0.7, size), k.stone, 1, 0.2)


def fish_tank(k):
    """1 by 1, 1.12 tall: a lit tank on a slatted stand."""
    splayed(k, (-0.36, 0.36), (-0.16, 0.16), 0.2, k.timber[1], 0.03)
    box(k, (0, 0.38, 0), (0.88, 0.38, 0.46), k.timber[0], 0.02)
    for i in range(11):
        box(k, (-0.38 + i * 0.076, 0.38, 0.235), (0.05, 0.32, 0.02), k.plank[i % 3], 0.005)
    box(k, (0, 0.59, 0), (0.92, 0.04, 0.5), k.timber[0], 0.01)
    tank(k, 0.42, 0.21, 0.62, 1.1)
    k.blob((-0.2, 0.7, -0.06), (0.1, 0.07, 0.08), k.stone[2], 2, 0.16)
    k.path([(0.02, 0.68, -0.05), (0.13, 0.78, -0.02), (0.24, 0.74, 0.03), (0.3, 0.86, 0.0)], [0.028, 0.024, 0.018, 0.008], k.timber[0], 7)


def aquarium(k):
    """2 by 1, 1.36 tall: a long tank on a walnut cabinet."""
    box(k, (0, 0.05, -0.02), (1.7, 0.1, 0.5), k.black, 0.01)
    box(k, (0, 0.33, 0), (1.84, 0.48, 0.62), k.timber[0], 0.02)
    for i in range(3):
        x = (i - 1) * 0.6
        box(k, (x, 0.33, 0.312), (0.56, 0.42, 0.02), k.plank[1], 0.01)
        box(k, (x, 0.33, 0.322), (0.44, 0.3, 0.016), k.rattan, 0.006)
        k.blob((x + 0.23, 0.33, 0.335), (0.016,) * 3, k.brass, 1, 0)
    box(k, (0, 0.59, 0), (1.9, 0.045, 0.66), k.timber[1], 0.012)
    tank(k, 0.88, 0.27, 0.62, 1.32)
    # A stone arch to swim through, and driftwood.
    for i in range(9):
        a = math.pi * i / 8
        k.blob((-0.42 + math.cos(a) * 0.17, 0.69 + math.sin(a) * 0.2, -0.03), (0.062, 0.056, 0.075), k.stone, 1, 0.18)
    k.blob((0.62, 0.71, -0.08), (0.15, 0.1, 0.11), k.stone[0], 2, 0.16)
    k.path([(0.1, 0.68, 0.02), (0.24, 0.84, -0.04), (0.42, 0.86, -0.06), (0.52, 1.04, -0.02)], [0.04, 0.032, 0.024, 0.01], k.timber[2], 7)
    k.path([(0.3, 0.85, -0.05), (0.3, 1.0, 0.04), (0.24, 1.1, 0.06)], [0.022, 0.014, 0.006], k.timber[2], 6)


def sunset_rug(k):
    """3 by 2: bands of colour rising round a sun."""
    box(k, (0, 0.006, 0), (2.9, 0.012, 1.86), k.cream, 0.004)
    box(k, (0, 0.009, 0), (2.8, 0.012, 1.76), k.brown, 0.004)
    foot = 0.84
    for step, (radius, mat) in enumerate(((1.36, k.red[1]), (1.16, k.orange), (0.96, k.mustard),
                                          (0.76, k.cream), (0.56, k.teal[1]), (0.38, k.mustard))):
        y = 0.017 + step * 0.002
        arc = [(math.cos(a) * radius, foot - min(math.sin(a) * radius, 1.68))
               for a in (math.pi * i / 28 for i in range(29))]
        k.c.face([P(x, y, z) for x, z in arc][::1], mat)
    for i in range(20):
        for x in (-1.47, 1.47):
            box(k, (x, 0.006, -0.88 + i * 0.0926), (0.08, 0.008, 0.03), k.cream, 0.002)


# ---------------------------------------------------------------------------
# Plants.


def split_leaf(k, base_at, out, size, mat):
    """A broad cupped leaf, deeply notched down both sides, hanging outward from its stalk."""
    out = Vector(out).normalized()
    side = Vector((out.z, 0, -out.x))
    base_at = Vector(base_at)
    rows, across = 24, 8
    spots = []
    for i in range(rows + 1):
        v = i / rows
        # Heart-shaped, with the lobes behind the stalk.
        half = 0.62 * math.sin(math.pi * min(1.0, 0.12 + v * 0.88) ** 0.72) ** 0.8 if v < 1 else 0.0
        notch = (0.5 + 0.5 * math.cos(v * math.tau * 4.5)) ** 3 * 0.42 if 0.25 < v < 0.92 else 0.0
        line = []
        for j in range(across + 1):
            u = j / across * 2 - 1
            wide = u * half * (1 - notch * abs(u) ** 2)
            along = v * 1.2 - 0.16 - 0.14 * abs(u) * (1 - v)
            rise = 0.16 * abs(wide) - 0.42 * v * v + 0.1 * v
            line.append(P(*(base_at + side * (wide * size) + out * (along * size) + Vector((0, rise * size, 0)))))
        spots.append(line)
    k.cloth(spots, mat)


def monstera(k):
    """1 by 1, about 1.3 tall, in a footed pot."""
    splayed(k, (-0.14, 0.14), (-0.14, 0.14), 0.2, k.timber, 0.04)
    k.lathe((0, 0.16, 0), [(0, 0.2), (0.04, 0.24), (0.3, 0.25), (0.31, 0.22)], k.cream, 20)
    k.lathe((0, 0.465, 0), [(0, 0.22), (0.01, 0.2)], k.brown, 16)
    for i in range(11):
        a = i * 2.4 + 0.3
        tall = 0.62 + (i % 5) * 0.15
        far = 0.3 - (i % 5) * 0.045
        tip = (math.sin(a) * far, tall, math.cos(a) * far)
        k.path([(math.sin(a) * 0.05, 0.46, math.cos(a) * 0.05),
                (math.sin(a) * far * 0.5, 0.46 + (tall - 0.46) * 0.7, math.cos(a) * far * 0.5), tip],
               [0.014, 0.011, 0.008], k.ivy[2], 5)
        split_leaf(k, tip, (math.sin(a), 0, math.cos(a)), 0.36 + (i % 3) * 0.05, k.ivy[i % 3])


def snake_plant(k):
    """1 by 1, 1 m tall: stiff banded blades in a glazed pot."""
    k.lathe((0, 0, 0), [(0, 0.17), (0.03, 0.2), (0.16, 0.23), (0.3, 0.2), (0.31, 0.17)],
            [k.orange, k.mustard, k.orange, k.orange], 20)
    k.lathe((0, 0.3, 0), [(0, 0.17), (0.01, 0.15)], k.brown, 14)
    for i in range(13):
        a, far = i * 2.4, 0.02 + (i % 5) * 0.025
        x, z = math.sin(a) * far, math.cos(a) * far
        tall = 0.72 - (i % 4) * 0.11
        lean = 0.07 + far * 0.9
        side = Vector((math.cos(a + 0.6), 0, -math.sin(a + 0.6)))
        spine = [Vector((x + math.sin(a) * lean * t * t, 0.3 + tall * t, z + math.cos(a) * lean * t * t))
                 for t in (0, 0.25, 0.5, 0.75, 1.0)]
        for n, (low, high) in enumerate(zip(spine, spine[1:])):
            for w0, w1, mat in (((0.042, 0.05, 0.05, 0.038)[n], (0.05, 0.05, 0.038, 0.002)[n], k.bloom[3]),
                                ((0.03, 0.038, 0.038, 0.027)[n], (0.038, 0.038, 0.027, 0.001)[n], k.ivy[(n + i) % 3])):
                front = side.cross(Vector((0, 1, 0))).normalized() * (0.0 if mat is k.bloom[3] else 0.004)
                for lift in ((front,) if mat is k.bloom[3] else (front, -front)):
                    k.c.face([P(*(low - side * w0 + lift)), P(*(low + side * w0 + lift)),
                              P(*(high + side * w1 + lift)), P(*(high - side * w1 + lift))], mat)


def trail(k, start, drop, sway, size=0.075, out=(0, 0.1, 1)):
    """A stem falling from `start`, in heart-like leaves to its tip."""
    points = [Vector(start) + Vector((math.sin(i * 0.9 + sway) * 0.035 + sway * 0.012 * i, -drop * i / 8, 0.012 * math.sin(i)))
              for i in range(9)]
    k.path([tuple(p) for p in points], [0.006] * 9, k.ivy[2], 4)
    count = max(4, round(drop * 22))
    for i in range(count):
        t = i / count * 8
        at = points[int(t)].lerp(points[min(8, int(t) + 1)], t % 1)
        side = 0.035 if i % 2 else -0.035
        k.leaf_at(at + Vector((side, 0, 0.012)), (side * 9 + out[0], out[1], out[2]),
                  size * (1.45 - 0.6 * i / count) * k.rng.uniform(0.85, 1.2), k.ivy)


def pothos_shelf(k):
    """Hung: a small shelf whose plants trail down the wall. Hangs from its shelf."""
    box(k, (0, 0, 0.1), (0.8, 0.035, 0.22), k.plank[0], 0.008)
    for x in (-0.28, 0.28):
        box(k, (x, -0.07, 0.05), (0.025, 0.12, 0.08), k.brass, 0.005)
    for x, mat, size in ((-0.24, k.cream, 0.085), (0.16, k.orange, 0.095)):
        k.lathe((x, 0.018, 0.1), [(0, size * 0.75), (0.12, size), (0.13, size * 0.85)], mat, 14)
        for i in range(26):
            a = i * 2.4
            r = 0.03 + (i % 6) * 0.014
            k.leaf_at((x + math.sin(a) * r, 0.17 + (5 - i % 6) * 0.018, 0.1 + math.cos(a) * r * 0.7),
                      (math.sin(a), 0.7, math.cos(a) + 0.4), 0.1, k.ivy)
        for n, (dx, drop) in enumerate(((-0.08, 0.62), (0.0, 0.92), (0.07, 0.5), (0.11, 0.76))):
            trail(k, (x + dx, 0.13, 0.19), drop - (0.14 if x < 0 else 0), n - 1.5)
    for i, mat in enumerate((k.red[1], k.teal[0], k.mustard)):
        box(k, (-0.075 + i * 0.03, 0.085, 0.1), (0.026, 0.13 + (i % 2) * 0.02, 0.12), mat, 0.004)


def macrame(k):
    """Hung: a knotted cotton hanger with a trailing plant. Hangs from its hook."""
    k.rod((0, 0, 0), (0, 0, 0.16), 0.012, k.brass, 8)
    k.blob((0, 0, 0.16), (0.022,) * 3, k.brass, 1, 0)
    k.blob((0, -0.07, 0.16), (0.03, 0.035, 0.03), k.rope, 2, 0)
    pot = -0.72
    for i in range(4):
        a = math.tau * (i + 0.5) / 4
        rim = (math.sin(a) * 0.15, pot + 0.2, 0.17 + math.cos(a) * 0.13)
        k.path([(0, -0.06, 0.16), (rim[0] * 0.6, -0.3, 0.165 + math.cos(a) * 0.07), rim,
                (math.sin(a) * 0.1, pot, 0.17 + math.cos(a) * 0.09), (0, pot - 0.07, 0.17)],
               [0.009] * 5, k.rope, 5)
        k.blob((rim[0] * 0.6, -0.3, 0.165 + math.cos(a) * 0.07), (0.018, 0.024, 0.018), k.rope, 1, 0)
    k.lathe((0, pot, 0.17), [(0, 0.09), (0.1, 0.13), (0.17, 0.135), (0.18, 0.12)], [k.clay, k.cream, k.clay], 16)
    k.blob((0, pot - 0.08, 0.17), (0.03, 0.035, 0.03), k.rope, 2, 0)
    for i in range(7):
        x = (i - 3) * 0.012
        k.rod((x * 0.6, pot - 0.1, 0.17), (x * 2, pot - 0.3, 0.17), 0.005, k.rope, 4)
    for i in range(44):
        a = i * 2.4
        r = 0.03 + (i % 6) * 0.022
        k.leaf_at((math.sin(a) * r, pot + 0.26 - (i % 6) * 0.012, 0.17 + math.cos(a) * r * 0.8),
                  (math.sin(a), 0.7, math.cos(a) + 0.3), 0.11, k.leaf)
    for n, (dx, drop) in enumerate(((-0.13, 0.4), (-0.05, 0.56), (0.06, 0.34), (0.13, 0.5))):
        trail(k, (dx, pot + 0.18, 0.29 - abs(dx) * 0.5), drop, n - 1.5, 0.065)


def garland(k, drops):
    """A vine along the top of one metre of wall. Its ends meet those of the next."""
    run = [(-0.5 + i / 10, -0.13 * math.sin(math.pi * i / 10), 0.05) for i in range(11)]
    k.creeper(run, (0, 0, 1), 0.075, None, 58, 0.115)
    for x, drop in drops:
        trail(k, (x, -0.13 * math.sin(math.pi * (x + 0.5)), 0.07), drop, x * 3, 0.07)
    return run


def ivy_garland(k):
    garland(k, ((-0.4, 0.5), (-0.22, 0.24), (-0.02, 0.62), (0.2, 0.34), (0.38, 0.52)))


def vine_lights(k):
    """The same vine, wound with small warm bulbs."""
    garland(k, ((-0.36, 0.34), (-0.08, 0.2), (0.16, 0.42), (0.4, 0.26)))
    wire = [(-0.5 + i / 20, -0.05 - 0.17 * abs(math.sin(math.pi * i / 10)), 0.13) for i in range(21)]
    k.path(wire, [0.004] * 21, k.brown, 4)
    for i in range(1, 20, 2):
        x, y, z = wire[i]
        k.rod((x, y, z), (x, y - 0.025, z), 0.008, k.brown, 6)
        k.blob((x, y - 0.045, z), (0.02, 0.026, 0.02), k.warm, 1, 0)


# ---------------------------------------------------------------------------
# On the wall.


def record_wall(k):
    """Hung: four sleeves and a gold disc in a frame, about its middle."""
    for i, (x, y) in enumerate(((-0.21, 0.21), (0.21, 0.21), (-0.21, -0.21))):
        box(k, (x, y, 0.012), (0.39, 0.39, 0.02), k.timber[1], 0.006)
        sleeve(k, (x, y, 0.028), 0.34, i)
    box(k, (0.21, -0.21, 0.012), (0.39, 0.39, 0.02), k.timber[1], 0.006)
    box(k, (0.21, -0.21, 0.023), (0.35, 0.35, 0.01), k.cream, 0.003)
    for r, mat, z in ((0.15, k.vinyl, 0.026), (0.115, k.grey, 0.03), (0.11, k.vinyl, 0.032), (0.05, k.orange, 0.035)):
        disc(k, (0.21, -0.21, z), r, mat, 0.006, 26)
    disc(k, (0.21, -0.21, 0.04), 0.008, k.cream, 0.004, 8)


def sun_clock(k):
    """Hung: a clock with rays of brass and teak."""
    for i in range(24):
        a = math.tau * i / 24
        long = 0.4 if i % 2 == 0 else 0.29
        k.rod((math.cos(a) * 0.12, math.sin(a) * 0.12, 0.03),
              (math.cos(a) * long, math.sin(a) * long, 0.03), 0.012,
              k.brass if i % 2 else k.timber[2], 6, 0.004)
        if i % 2 == 0:
            k.blob((math.cos(a) * long, math.sin(a) * long, 0.03), (0.018,) * 3, k.brass, 1, 0)
    disc(k, (0, 0, 0.02), 0.155, k.timber[0], 0.03, 28)
    disc(k, (0, 0, 0.045), 0.13, k.cream, 0.01, 28)
    for i in range(12):
        a = math.tau * i / 12
        box(k, (math.cos(a) * 0.108, math.sin(a) * 0.108, 0.057), (0.008, 0.022, 0.004), k.brown, 0.001, roll=a - math.pi / 2)
    for angle, long, thick in ((0.9, 0.065, 0.012), (2.5, 0.095, 0.008)):
        k.rod((0, 0, 0.06), (math.cos(angle) * long, math.sin(angle) * long, 0.06), thick / 2, k.black, 5)
    disc(k, (0, 0, 0.058), 0.013, k.brass, 0.01, 10)


def photo_string(k):
    """Hung: instant photographs pegged along two strings."""
    skies = ((k.teal[2], k.leaf[0]), (k.orange, k.brown), (k.mustard, k.red[1]), (k.bloom[2], k.teal[0]),
             (k.teal[1], k.rattan), (k.bloom[0], k.leaf[1]))
    for row in range(2):
        top = 0.26 - row * 0.32
        line = [(-0.46 + i * 0.115, top - 0.05 * math.sin(math.pi * i / 8), 0.025) for i in range(9)]
        k.path(line, [0.004] * 9, k.rope, 4)
        for end in (line[0], line[-1]):
            k.blob(end, (0.013,) * 3, k.brass, 1, 0)
        for n in range(3):
            x, y, _ = line[1 + n * 3 if n < 2 else 7]
            sky, land = skies[row * 3 + n]

            def photo():
                box(k, (0, -0.1, 0), (0.17, 0.2, 0.006), k.cream, 0.001)
                box(k, (0, -0.085, 0.004), (0.14, 0.135, 0.004), sky, 0.001)
                box(k, (0, -0.128, 0.006), (0.14, 0.05, 0.004), land, 0.001)
                disc(k, (0.03 - n * 0.02, -0.065, 0.005), 0.018, k.cream, 0.004, 10)
                box(k, (0, 0.0, 0.006), (0.014, 0.045, 0.012), k.plank[2], 0.002)

            mark = len(k.c.points)
            photo()
            swing = Matrix.Rotation((n - 1) * 0.07 + (0.04 if row else -0.03), 3, "Y")
            for i in range(mark, len(k.c.points)):
                k.c.points[i] = tuple(swing @ Vector(k.c.points[i]) + P(x, y, 0.035))


PIECES = (
    console_tv, game_console, computer_desk, hifi, record_crate, boombox, arcade, jukebox,
    lava_lamp, arc_lamp, mushroom_lamp, rotary_phone, retro_fridge, bean_bag, papasan, fish_tank,
    sunset_rug, monstera, snake_plant, pothos_shelf, macrame, ivy_garland, vine_lights,
    record_wall, sun_clock, photo_string, aquarium,
)


def export(pieces, first):
    """Builds the pieces named after `--`, or all of them, into `assets/farm/home`."""
    wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    for seed, build in enumerate(pieces):
        name = build.__name__.replace("_", "-")
        if wanted and name not in wanted:
            continue
        bpy.ops.wm.read_factory_settings(use_empty=True)
        kit = Retro(seed + first)
        build(kit)
        kit.c.build(name)
        piece = bpy.data.objects[name]
        bpy.context.view_layer.objects.active = piece
        piece.select_set(True)
        finish(piece, kit.edges)
        bpy.ops.export_scene.gltf(filepath=str(assets / "home" / (name + ".glb")), export_format="GLB",
                                  export_apply=True, export_vertex_color="ACTIVE")
        piece.data.calc_loop_triangles()
        print("triangles", name, len(piece.data.loop_triangles))


if __name__ == "__main__":
    export(PIECES, 101)
