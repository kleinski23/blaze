"""Build the flowers, shrubs, grasses and rocks scattered about the yard, all low poly.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-flora.py
"""
import math
import random
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

root = Path(__file__).resolve().parents[1]
out = root / "assets/farm/flora"
UP = Vector((0, 0, 1))


def material(name, hex_color, roughness=0.9):
    def linear(channel):
        value = int(channel, 16) / 255
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4

    mat = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    color = (*[linear(hex_color[i:i + 2]) for i in (0, 2, 4)], 1.0)
    mat.diffuse_color = color
    mat.use_nodes = True
    mat.use_backface_culling = False
    shader = mat.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = roughness
    mat["matte"] = roughness >= 0.9
    return mat


def painted():
    """The one matte material, taking its colour from the mesh."""
    mat = bpy.data.materials.get("Flora paint")
    if mat:
        return mat
    mat = material("Flora paint", "FFFFFF")
    nodes = mat.node_tree
    attribute = nodes.nodes.new("ShaderNodeVertexColor")
    attribute.layer_name = "Color"
    nodes.links.new(attribute.outputs["Color"], nodes.nodes["Principled BSDF"].inputs["Base Color"])
    return mat


class Clump:
    """Collects faces by material, then becomes one object."""

    def __init__(self):
        self.points, self.faces, self.mats, self.slots = [], [], [], []

    def face(self, corners, mat):
        if mat not in self.mats:
            self.mats.append(mat)
        start = len(self.points)
        self.points += [tuple(c) for c in corners]
        self.faces.append(range(start, start + len(corners)))
        self.slots.append(self.mats.index(mat))

    def blade(self, base, tip, width, mat, sag=0.0):
        """A pointed leaf or grass blade, folded in two segments."""
        along = tip - base
        side = along.cross(UP)
        side = side.normalized() if side.length > 1e-6 else Vector((1, 0, 0))
        middle = base + along * 0.5 + UP * sag
        self.face([base, middle + side * width, middle - side * width], mat)
        self.face([middle - side * width, middle + side * width, tip], mat)

    def stem(self, base, tip, thick, mat):
        side = (tip - base).orthogonal().normalized() * thick
        other = (tip - base).cross(side).normalized() * thick
        ring = [side, -side * 0.5 + other * 0.87, -side * 0.5 - other * 0.87]
        for i in range(3):
            a, b = ring[i], ring[(i + 1) % 3]
            self.face([base + a, base + b, tip + b * 0.6, tip + a * 0.6], mat)

    def head(self, center, radius, petals, petal, heart, cup=0.25):
        for i in range(petals):
            angle = i * math.tau / petals
            out_ = Vector((math.cos(angle), math.sin(angle), cup))
            self.blade(center, center + out_ * radius, radius * 0.34, petal)
        self.gem(center + UP * radius * 0.15, (radius * 0.36, radius * 0.36, radius * 0.24), heart)

    def gem(self, center, radii, mat, rng=None, rough=0.0, turns=6):
        """A faceted ball: two points and two rings."""
        def jitter():
            return rng.uniform(1 - rough, 1 + rough) if rng else 1.0

        rings = []
        for level in (-0.5, 0.5):
            flat = math.sqrt(1 - level * level)
            angles = [i * math.tau / turns + level for i in range(turns)]
            rings.append([center + Vector((math.cos(angle) * radii[0] * flat * jitter(),
                                           math.sin(angle) * radii[1] * flat * jitter(),
                                           level * radii[2] * jitter())) for angle in angles])
        bottom, top = center - UP * radii[2], center + UP * radii[2] * jitter()
        low, high = rings
        for i in range(turns):
            j = (i + 1) % turns
            self.face([bottom, low[j], low[i]], mat)
            self.face([low[i], low[j], high[j]], mat)
            self.face([low[i], high[j], high[i]], mat)
            self.face([high[i], high[j], top], mat)

    def build(self, name):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], [list(f) for f in self.faces])
        # The game draws one mesh for each material, a thousand plants over, so every matte
        # colour is painted on the corners and shares one. Glossy parts keep their own.
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
        used = []
        for poly, slot in zip(mesh.polygons, self.slots):
            mat = self.mats[slot]
            matte = mat["matte"]
            color = tuple(mat.diffuse_color) if matte else (1.0, 1.0, 1.0, 1.0)
            for loop in poly.loop_indices:
                paint.data[loop].color = color
            shared = painted() if matte else mat
            if shared not in used:
                used.append(shared)
                mesh.materials.append(shared)
            poly.material_index = used.index(shared)
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)


GREENS = ("5C7B38", "739245", "8CA851")


def greens():
    return [material(f"Flora green {i}", color) for i, color in enumerate(GREENS)]


def foliage(clump, rng, count, spread, height, width=0.022):
    mats = greens()
    for _ in range(count):
        base = Vector((rng.uniform(-spread, spread) * 0.45, rng.uniform(-spread, spread) * 0.45, 0))
        angle = rng.uniform(0, math.tau)
        tip = base + Vector((math.cos(angle) * spread, math.sin(angle) * spread,
                             rng.uniform(height * 0.4, height)))
        clump.blade(base, tip, width, rng.choice(mats), 0.03)


def flowers(clump, rng, count, spread, height, draw):
    stem = material("Flower stem", "64823C")
    for i in range(count):
        angle, reach = i * 2.4, spread * math.sqrt((i + 0.5) / count)
        base = Vector((math.cos(angle) * reach * 0.7, math.sin(angle) * reach * 0.7, 0))
        top = Vector((math.cos(angle) * reach, math.sin(angle) * reach,
                      height * rng.uniform(0.65, 1.1)))
        clump.stem(base, top, 0.008, stem)
        draw(clump, rng, top)


def daisy(clump, rng):
    white, gold = material("Daisy petal", "F4EEDC"), material("Daisy heart", "E0A93A")
    foliage(clump, rng, 16, 0.13, 0.11)
    flowers(clump, rng, 7, 0.17, 0.19, lambda c, r, at: c.head(at, 0.055, 8, white, gold))


def buttercup(clump, rng):
    yellow, heart = material("Buttercup petal", "F2C53D"), material("Buttercup heart", "C9782B")
    foliage(clump, rng, 14, 0.13, 0.10)
    flowers(clump, rng, 9, 0.18, 0.14, lambda c, r, at: c.head(at, 0.043, 5, yellow, heart, 0.6))


def poppy(clump, rng):
    red, dark = material("Poppy petal", "C94A36"), material("Poppy heart", "3A2A2C")
    foliage(clump, rng, 14, 0.14, 0.14)
    flowers(clump, rng, 6, 0.17, 0.27, lambda c, r, at: c.head(at, 0.068, 5, red, dark, 0.75))


def spikes(petal_a, petal_b, height):
    def grow(clump, rng):
        mats = [material(f"Spike {petal_a}", petal_a), material(f"Spike {petal_b}", petal_b)]
        foliage(clump, rng, 18, 0.14, 0.14, 0.016)

        def spike(c, r, at):
            for level in range(6):
                size = 0.030 * (1 - level / 9)
                turn = level * 2.4
                c.gem(at + Vector((math.cos(turn) * size * 0.6, math.sin(turn) * size * 0.6,
                                   level * 0.027 - 0.05)), (size, size, size * 1.2),
                      mats[level % 2], turns=4)

        flowers(clump, rng, 9, 0.16, height, spike)

    return grow


def sunflower(clump, rng):
    yellow, heart = material("Sunflower petal", "EDB22F"), material("Sunflower heart", "5A3A22")
    stem = material("Flower stem", "64823C")
    for x, y, tall in ((-0.11, 0.02, 0.56), (0.10, 0.07, 0.44), (0.03, -0.11, 0.34)):
        base, top = Vector((x, y, 0)), Vector((x, y - 0.03, tall))
        clump.stem(base, top, 0.016, stem)
        for level in (0.3, 0.55, 0.75):
            angle = rng.uniform(0, math.tau)
            at = base.lerp(top, level)
            clump.blade(at, at + Vector((math.cos(angle) * 0.13, math.sin(angle) * 0.13, 0.03)),
                        0.04, greens()[1], 0.02)
        # The head tips forward to face the path.
        face = Matrix.Rotation(math.radians(55), 3, "X")
        for i in range(13):
            angle = i * math.tau / 13
            out_ = face @ Vector((math.cos(angle), math.sin(angle), 0.12))
            clump.blade(top, top + out_ * 0.115, 0.027, yellow)
        clump.gem(top + face @ Vector((0, 0, 0.012)), (0.048, 0.042, 0.038), heart, turns=8)


def shrub(berry):
    def grow(clump, rng):
        mats = greens()
        core = material("Shrub shade", "3F5A2E")
        fruit = material(f"Berry {berry}", berry, 0.6)
        for x, y, z, r in ((0, 0, 0.16, 0.19), (-0.17, 0.05, 0.11, 0.13), (0.16, -0.04, 0.12, 0.14)):
            center = Vector((x, y, z))
            clump.gem(center, (r * 0.72, r * 0.72, r * 0.7), core, rng, 0.15, 7)
            for _ in range(int(r * 520)):
                turn, rise = rng.uniform(0, math.tau), rng.uniform(-0.6, 1)
                flat = math.sqrt(1 - rise * rise)
                out_ = Vector((math.cos(turn) * flat, math.sin(turn) * flat, rise))
                at = center + out_ * r * rng.uniform(0.8, 1.05)
                clump.blade(at, at + out_ * 0.02 + Vector((rng.uniform(-0.04, 0.04),
                                                           rng.uniform(-0.04, 0.04), -0.045)),
                            0.022, mats[min(2, max(0, int((rise + 0.6) * 1.9)))])
            for _ in range(9):
                turn, rise = rng.uniform(0, math.tau), rng.uniform(0, 0.9)
                flat = math.sqrt(1 - rise * rise)
                clump.gem(center + Vector((math.cos(turn) * flat, math.sin(turn) * flat, rise)) * r * 1.08,
                          (0.022, 0.022, 0.022), fruit, turns=5)

    return grow


def fern(clump, rng):
    mats = greens()
    for frond in range(9):
        angle = frond * math.tau / 9 + rng.uniform(-0.2, 0.2)
        out_ = Vector((math.cos(angle), math.sin(angle), 0))
        side = out_.cross(UP)
        reach, tall = rng.uniform(0.2, 0.3), rng.uniform(0.14, 0.24)
        last = Vector()
        for step in range(1, 7):
            t = step / 6
            at = out_ * (reach * t) + UP * (tall * math.sin(math.pi * t * 0.72))
            clump.stem(last, at, 0.005, mats[0])
            for sign in (-1, 1):
                clump.blade(at, at + side * sign * 0.075 * (1 - t * 0.7) + out_ * 0.03,
                            0.017, mats[frond % 3])
            last = at


def grass(seed_head):
    def grow(clump, rng):
        foliage(clump, rng, 22, 0.11, 0.21, 0.012)
        if seed_head:
            seed = material("Grass seed", "D8C277")
            flowers(clump, rng, 6, 0.11, 0.28,
                    lambda c, r, at: c.gem(at, (0.013, 0.013, 0.04), seed, turns=4))

    return grow


def mushroom(clump, rng):
    cap, gill = material("Toadstool cap", "B8503C"), material("Toadstool stem", "EADFC4")
    spot = material("Toadstool spot", "F6EFD8")
    for x, y, size in ((0, 0, 1.0), (0.09, 0.05, 0.66), (-0.05, 0.08, 0.5)):
        top = Vector((x, y, 0.11 * size))
        clump.stem(Vector((x, y, 0)), top, 0.022 * size, gill)
        clump.gem(top, (0.065 * size, 0.065 * size, 0.04 * size), cap, turns=8)
        for i in range(4):
            angle = i * 1.7
            clump.gem(top + Vector((math.cos(angle) * 0.038, math.sin(angle) * 0.038, 0.027)) * size,
                      (0.011 * size,) * 3, spot, turns=4)


def dome(rng, center, radius, rise_low=-0.2):
    """A spot on the outside of a crown, and the way it faces."""
    turn, rise = rng.uniform(0, math.tau), rng.uniform(rise_low, 0.95)
    flat = math.sqrt(1 - rise * rise)
    out_ = Vector((math.cos(turn) * flat, math.sin(turn) * flat, rise))
    return center + out_ * radius, out_


def leaves(clump, rng, center, radius, count, mats, length, width):
    for _ in range(count):
        at, out_ = dome(rng, center, radius * rng.uniform(0.75, 1.02), -0.6)
        tip = at + out_ * length + Vector((rng.uniform(-length, length), rng.uniform(-length, length), -length))
        clump.blade(at, tip, width, rng.choice(mats), 0.01)


def blueberry(clump, rng):
    """A round, dense bush of small blue-green leaves and dusty blue clusters."""
    mats = [material(f"Blueberry leaf {i}", c) for i, c in enumerate(("4F7048", "628456", "789A63"))]
    fruit = [material("Blueberry ripe", "3F5590", 0.5), material("Blueberry bloom", "6C82B8", 0.5)]
    wood = material("Bush wood", "6B4A30")
    for x, y, z, r in ((0, 0, 0.2, 0.21), (-0.15, 0.08, 0.13, 0.14), (0.14, -0.07, 0.14, 0.15)):
        center = Vector((x, y, z))
        clump.stem(Vector((x * 0.3, y * 0.3, 0)), center, 0.014, wood)
        leaves(clump, rng, center, r, int(r * 620), mats, 0.035, 0.019)
        for _ in range(7):
            at, _ = dome(rng, center, r * 1.06, -0.1)
            for _ in range(5):
                offset = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-1, 0.4))) * 0.024
                clump.gem(at + offset, (0.018,) * 3, rng.choice(fruit), turns=5)


def canes(clump, rng, count, reach, height, leaf_mats, wood, fruit):
    """Arching canes with leaves along them and berries hanging near the tips."""
    for i in range(count):
        angle = i * math.tau / count + rng.uniform(-0.3, 0.3)
        out_ = Vector((math.cos(angle), math.sin(angle), 0))
        side = out_.cross(UP)
        far, tall = reach * rng.uniform(0.7, 1.15), height * rng.uniform(0.75, 1.15)
        last = Vector((out_.x * 0.03, out_.y * 0.03, 0))
        for step in range(1, 8):
            t = step / 7
            at = out_ * (far * t) + UP * (tall * math.sin(math.pi * t * 0.68))
            clump.stem(last, at, 0.009 * (1 - t * 0.5), wood)
            for sign in (-1, 1):
                clump.blade(at, at + side * sign * 0.085 + out_ * 0.03 + UP * 0.015,
                            0.034, rng.choice(leaf_mats), 0.012)
            if step >= 3:
                fruit(clump, rng, at + side * rng.uniform(-0.04, 0.04) - UP * 0.028)
            last = at


def raspberry(clump, rng):
    mats = [material(f"Raspberry leaf {i}", c) for i, c in enumerate(("6E8F3C", "85A648", "577531"))]
    red = [material("Raspberry ripe", "C62F55", 0.55), material("Raspberry deep", "9E1F42", 0.55)]

    def drupes(c, r, at):
        if r.random() > 0.75:
            return
        mat = r.choice(red)
        for i in range(6):
            a = i * 2.4
            c.gem(at + Vector((math.cos(a) * 0.012, math.sin(a) * 0.012, (i % 3 - 1) * 0.011)),
                  (0.014,) * 3, mat, turns=4)

    canes(clump, rng, 9, 0.3, 0.46, mats, material("Raspberry cane", "8A6A3E"), drupes)


def blackberry(clump, rng):
    """A low sprawling bramble, its fruit ripening from red to black."""
    mats = [material(f"Bramble leaf {i}", c) for i, c in enumerate(("3F5C2C", "527036", "6B8440"))]
    black, red = material("Blackberry ripe", "2B1B33", 0.35), material("Blackberry green", "9B2D35", 0.55)

    def drupes(c, r, at):
        mat = black if r.random() < 0.7 else red
        for i in range(5):
            a = i * 2.4
            c.gem(at + Vector((math.cos(a) * 0.014, math.sin(a) * 0.014, (i % 3 - 1) * 0.012)),
                  (0.017,) * 3, mat, turns=4)

    canes(clump, rng, 11, 0.4, 0.29, mats, material("Bramble cane", "6E3F3A"), drupes)


def strawberry(clump, rng):
    """A ground-hugging patch: three-part leaves, white flowers and red fruit."""
    mats = [material(f"Strawberry leaf {i}", c) for i, c in enumerate(("4E7A30", "69953C", "7FA84A"))]
    red, seed = material("Strawberry ripe", "D23B2E", 0.45), material("Strawberry seed", "F0D27A")
    white, heart = material("Strawberry petal", "F6F1E2"), material("Strawberry heart", "E3B23C")
    stem = material("Flower stem", "64823C")
    for i in range(22):
        angle, reach = i * 2.4, 0.3 * math.sqrt((i + 0.5) / 22)
        base = Vector((math.cos(angle) * reach, math.sin(angle) * reach, 0))
        top = base + Vector((0, 0, rng.uniform(0.06, 0.12)))
        clump.stem(base, top, 0.006, stem)
        turn = rng.uniform(0, math.tau)
        for leaf in range(3):
            a = turn + leaf * math.tau / 3
            clump.blade(top, top + Vector((math.cos(a) * 0.075, math.sin(a) * 0.075, -0.012)),
                        0.038, rng.choice(mats), 0.012)
    for i in range(14):
        angle, reach = i * 2.4 + 1.1, 0.32 * math.sqrt((i + 0.5) / 14)
        at = Vector((math.cos(angle) * reach, math.sin(angle) * reach, rng.uniform(0.03, 0.06)))
        clump.gem(at, (0.026, 0.026, 0.036), red, turns=7)
        for k in range(4):
            a = k * 1.6
            clump.gem(at + Vector((math.cos(a) * 0.025, math.sin(a) * 0.025, 0.004)), (0.004,) * 3, seed, turns=3)
        clump.blade(at + UP * 0.035, at + Vector((0.03, 0, 0.042)), 0.012, mats[1])
    for i in range(5):
        a = i * 2.4
        clump.head(Vector((math.cos(a) * 0.2, math.sin(a) * 0.2, 0.13)), 0.034, 5, white, heart, 0.4)


def cap(clump, rng, at, radius, high, mat, under, droop=0.3, turns=10):
    """A domed mushroom cap with a paler underside."""
    rim = []
    for i in range(turns):
        a = i * math.tau / turns
        wob = rng.uniform(0.88, 1.12)
        rim.append(at + Vector((math.cos(a) * radius * wob, math.sin(a) * radius * wob, -high * droop)))
    mid = [at + (p - at) * 0.62 + UP * high * 0.72 for p in rim]
    top = at + UP * high
    for i in range(turns):
        j = (i + 1) % turns
        clump.face([rim[i], rim[j], mid[j], mid[i]], mat)
        clump.face([mid[i], mid[j], top], mat)
        clump.face([at + UP * high * 0.08, rim[j], rim[i]], under)


def troop(draw):
    """Mushrooms of one kind in a little family, over a few fallen leaves."""
    def grow(clump, rng):
        litter = [material(f"Leaf litter {i}", c) for i, c in enumerate(("9A6A32", "7E5A2C", "A98A3E"))]
        for _ in range(16):
            base = Vector((rng.uniform(-0.16, 0.16), rng.uniform(-0.16, 0.16), 0.006))
            a = rng.uniform(0, math.tau)
            clump.blade(base, base + Vector((math.cos(a) * 0.07, math.sin(a) * 0.07, 0.008)), 0.022,
                        rng.choice(litter))
        for x, y, size in ((0, 0, 1.0), (0.11, 0.05, 0.72), (-0.07, 0.1, 0.6), (-0.1, -0.06, 0.46)):
            draw(clump, rng, Vector((x, y, 0)), size)

    return grow


def chanterelle(clump, rng, base, size):
    gold = material("Chanterelle gold", "E8A124")
    pale = material("Chanterelle gill", "F2C154")
    top = base + Vector((0, 0, 0.09 * size))
    clump.stem(base, top, 0.026 * size, pale)
    turns = 11
    rim = []
    for i in range(turns):
        a = i * math.tau / turns
        wave = 1 + 0.2 * (i % 2)
        rim.append(top + Vector((math.cos(a) * 0.075 * size * wave, math.sin(a) * 0.075 * size * wave,
                                 (0.04 + 0.012 * (i % 3)) * size)))
    for i in range(turns):
        j = (i + 1) % turns
        clump.face([top, rim[i], rim[j]], gold)
        clump.face([top - UP * 0.025 * size, rim[j], rim[i]], pale)


def porcini(clump, rng, base, size):
    brown, under = material("Porcini cap", "9C5F2C", 0.6), material("Porcini pores", "D9C382")
    stem = material("Porcini stem", "E9DCBC")
    clump.gem(base + Vector((0, 0, 0.045 * size)), (0.042 * size, 0.042 * size, 0.055 * size), stem, turns=8)
    top = base + Vector((0, 0, 0.1 * size))
    clump.stem(base + UP * 0.05 * size, top, 0.03 * size, stem)
    cap(clump, rng, top, 0.085 * size, 0.055 * size, brown, under, 0.15)


def morel(clump, rng, base, size):
    dark, ridge = material("Morel pit", "6E5030"), material("Morel ridge", "B08C58")
    stem = material("Morel stem", "E6D9B6")
    neck = base + Vector((0, 0, 0.065 * size))
    clump.stem(base, neck, 0.024 * size, stem)
    center = neck + UP * 0.06 * size
    clump.gem(center, (0.044 * size, 0.044 * size, 0.075 * size), dark, rng, 0.12, 9)
    for row in range(4):
        level = -0.6 + row * 0.4
        flat = math.sqrt(1 - level * level)
        for i in range(6):
            a = i * math.tau / 6 + row * 0.5
            clump.gem(center + Vector((math.cos(a) * 0.043 * flat, math.sin(a) * 0.043 * flat,
                                       level * 0.07)) * size, (0.015 * size,) * 3, ridge, turns=4)


def parasol(clump, rng, base, size):
    tan, scale = material("Parasol cap", "D6BF92"), material("Parasol scale", "8C6A44")
    under, stem = material("Parasol gill", "F1E8D2"), material("Parasol stem", "C9B48E")
    top = base + Vector((0, 0, 0.17 * size))
    clump.stem(base, top, 0.016 * size, stem)
    cap(clump, rng, top, 0.095 * size, 0.045 * size, tan, under, 0.4)
    clump.gem(top + UP * 0.043 * size, (0.026 * size, 0.026 * size, 0.012 * size), scale, turns=6)
    for i in range(7):
        a = i * 2.4
        clump.gem(top + Vector((math.cos(a) * 0.05, math.sin(a) * 0.05, 0.027)) * size,
                  (0.009 * size, 0.009 * size, 0.005 * size), scale, turns=4)


FLORA = {
    "daisy": daisy,
    "buttercup": buttercup,
    "poppy": poppy,
    "lavender": spikes("8B6FB0", "A88CC9", 0.27),
    "bluebell": spikes("5878B8", "7E9BD0", 0.20),
    "foxglove": spikes("C9708F", "E3A0B2", 0.38),
    "sunflower": sunflower,
    "berry-bush": shrub("B7394A"),
    "bloom-bush": shrub("EFE3C8"),
    "fern": fern,
    "tuft": grass(False),
    "seed-grass": grass(True),
    "toadstools": mushroom,
    "blueberry-bush": blueberry,
    "raspberry-bush": raspberry,
    "blackberry-bush": blackberry,
    "strawberry-patch": strawberry,
    "chanterelles": troop(chanterelle),
    "porcini": troop(porcini),
    "morels": troop(morel),
    "parasols": troop(parasol),
}

if __name__ == "__main__":
    out.mkdir(exist_ok=True)
    for seed, (name, grow) in enumerate(FLORA.items()):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        clump = Clump()
        grow(clump, random.Random(seed + 11))
        clump.build(name)
        bpy.ops.export_scene.gltf(filepath=str(out / (name + ".glb")), export_format="GLB")
