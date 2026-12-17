"""Build the chunky storybook orchard trees and the things cleared from the field.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-world.py
"""
import math
import random
import runpy
from pathlib import Path

import bpy
from mathutils import Matrix, Vector, noise

root = Path(__file__).resolve().parents[1]
assets = root / "assets/farm"
flora = runpy.run_path(str(Path(__file__).with_name("model-flora.py")))
material, Clump = flora["material"], flora["Clump"]
UP = Vector((0, 0, 1))


def ball(clump, center, radii, mats, rng, level=3, lumps=0.13):
    """A lumpy faceted ball, lit from above: `mats` runs from underside to crown."""
    points = []
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=level, radius=1.0)
    obj = bpy.context.object
    seed = Vector((rng.uniform(-9, 9), rng.uniform(-9, 9), rng.uniform(-9, 9)))
    for vertex in obj.data.vertices:
        swell = 1 + noise.noise(vertex.co * 2.3 + seed) * lumps * 2
        points.append(center + Vector([vertex.co[i] * radii[i] * swell for i in range(3)]))
    for face in obj.data.polygons:
        corners = [points[i] for i in face.vertices]
        rise = face.normal.z * 0.5 + 0.5 + rng.uniform(-0.09, 0.09)
        clump.face(corners, mats[min(len(mats) - 1, max(0, int(rise * len(mats))))])
    bpy.data.objects.remove(obj, do_unlink=True)


def limb(clump, path, radii, mat, sides=8, rng=None, ridge=0.0, cap=None):
    """A tapered tube through `path`; `ridge` roughens it into bark."""
    rings = []
    spin = [1 + (rng.uniform(-ridge, ridge) if rng else 0) for _ in range(sides)]
    for index, (at, radius) in enumerate(zip(path, radii)):
        ahead = path[min(index + 1, len(path) - 1)] - path[max(index - 1, 0)]
        turn = UP.rotation_difference(ahead.normalized()).to_matrix()
        rings.append([at + turn @ Vector((math.cos(a) * radius * spin[i],
                                          math.sin(a) * radius * spin[i], 0))
                      for i, a in enumerate(math.tau * k / sides for k in range(sides))])
    for low, high in zip(rings, rings[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            clump.face([low[i], low[j], high[j], high[i]], mat[i % len(mat)] if isinstance(mat, tuple) else mat)
    if cap:
        clump.face(rings[-1], cap)
        clump.face(rings[0][::-1], cap)


def growth_rings(clump, center, normal, radius, pale, dark):
    turn = UP.rotation_difference(normal.normalized()).to_matrix()
    for step, (size, mat) in enumerate(((0.86, pale), (0.60, dark), (0.50, pale),
                                        (0.26, dark), (0.16, pale))):
        lift = normal.normalized() * (0.002 * (step + 1))
        clump.face([center + lift + turn @ Vector((math.cos(a) * radius * size,
                                                   math.sin(a) * radius * size, 0))
                    for a in (math.tau * k / 11 for k in range(11))], mat)


def roots(clump, rng, count, radius, reach, mat):
    for index in range(count):
        angle = index * math.tau / count + rng.uniform(-0.3, 0.3)
        out = Vector((math.cos(angle), math.sin(angle), 0))
        limb(clump, [out * radius * 0.5 + UP * 0.16, out * (radius + reach * 0.4) + UP * 0.05,
                     out * (radius + reach) + UP * 0.004],
             [radius * 0.45, radius * 0.3, 0.012], mat, 6)


def tree(pear):
    def grow(clump, rng):
        wood = material("Chestnut", "805035")
        amber = material("Sunlit bark", "996746")
        umber = material("Bark folds", "603D30")
        bark = (wood, amber, wood, umber, wood, wood, amber, wood, umber, wood, amber, wood)
        greens = [material(f"Canopy {i}", color) for i, color in enumerate(
            ("365D3A", "507C40", "709745", "99B550", "BDD16B") if pear else
            ("244F3B", "376944", "50864A", "7DA64E", "AAC75F"))]
        # The main fork bends away from the weight of the lower bough.
        bend = -1 if pear else 1
        fork = Vector((0.10 * bend, -0.03, 0.86))
        limb(clump, [Vector((0, 0, -0.04)), Vector((-0.04 * bend, 0, 0.22)),
                     Vector((0, 0.02, 0.55)), fork, Vector((-0.06 * bend, 0.05, 1.26)),
                     Vector((-0.21 * bend, 0.02, 1.62)), UP * 2.12],
             [0.31, 0.205, 0.16, 0.165, 0.123, 0.082, 0.04], bark, 12, rng, 0.09)
        roots(clump, rng, 6, 0.2, 0.23, bark)
        for i in range(4):
            angle = i * math.pi / 2 + 0.18
            out = Vector((bend * math.cos(angle), math.sin(angle), 0))
            joint = fork.lerp(UP * 1.36, i * 0.29)
            elbow = out * (0.32 if pear else 0.42) + UP * (1.22 + i * 0.105)
            tip = out * (0.46 if pear else 0.62) + UP * 1.98
            limb(clump, [joint, elbow, elbow.lerp(tip, 0.52) + out * 0.085, tip],
                 [0.116, 0.087, 0.052, 0.019], bark, 8)
            limb(clump, [elbow, elbow + UP * 0.24 - out * 0.06, UP * 1.96],
                 [0.054, 0.034, 0.012], wood, 6)
        for i in range(8):
            angle = i * 2.4
            base = Vector((math.cos(angle), math.sin(angle), 0)) * rng.uniform(0.19, 0.32)
            ball(clump, base, (0.14, 0.11, 0.085), greens[:3], rng, 1)
        # (x, y, z, radius): a few big rounded masses read at a distance.
        masses = ([(0, 0, 2.02, 0.74), (-0.46, 0.06, 1.72, 0.50), (0.47, -0.08, 1.76, 0.52),
                   (0.06, -0.44, 1.70, 0.46), (-0.08, 0.42, 1.80, 0.46), (-0.20, -0.10, 2.52, 0.50),
                   (0.24, 0.14, 2.82, 0.36)] if pear else
                  [(0, 0, 2.00, 0.80), (-0.70, 0.08, 1.76, 0.54), (0.70, -0.06, 1.80, 0.56),
                   (0.10, -0.58, 1.72, 0.50), (-0.12, 0.58, 1.84, 0.52), (-0.34, -0.14, 2.42, 0.54),
                   (0.38, 0.16, 2.36, 0.52)])
        for x, y, z, r in masses:
            # Held high and close, so the farmer shows beneath.
            center, r = Vector((x * 0.85, y * 0.85, z + 0.2)), r * 0.86
            ball(clump, center, (r, r, r * 0.82), greens, rng)
            # Tufts break the outline so it reads as leaves, not balloons.
            for _ in range(int(r * 46)):
                turn, rise = rng.uniform(0, math.tau), rng.uniform(-0.55, 1)
                flat = math.sqrt(1 - rise * rise)
                out = Vector((math.cos(turn) * flat, math.sin(turn) * flat, rise))
                at = center + Vector((out.x * r, out.y * r, out.z * r * 0.82)) * 0.97
                tone = greens[min(4, max(0, int((rise + 0.55) * 2.6 + rng.uniform(-0.3, 1.0))))]
                tangent = Vector((-math.sin(turn), math.cos(turn), 0))
                for spread in (-0.105, 0, 0.105):
                    tip = at + out * rng.uniform(0.12, 0.20) + tangent * spread
                    clump.blade(at - out * 0.065, tip - UP * abs(spread), 0.065, tone, 0.035)

    return grow


def stump(clump, rng):
    bark, hollow = material("Stump bark", "7A4E32"), material("Stump split", "4E3122")
    pale, ring = material("Cut wood", "DDB377"), material("Growth ring", "A97847")
    cap, stalk = material("Stump fungus", "D8874A"), material("Fungus stalk", "EAD9BC")
    moss = [material(f"Stump moss {i}", color) for i, color in enumerate(("5E7436", "7C9142"))]
    limb(clump, [Vector((0, 0, 0)), Vector((0, 0, 0.09)), Vector((0, 0, 0.33))],
         [0.33, 0.27, 0.255], bark, 11, rng, 0.14, cap=pale)
    growth_rings(clump, Vector((0, 0, 0.33)), UP, 0.25, pale, ring)
    roots(clump, rng, 5, 0.26, 0.19, bark)
    # The splinter left where the trunk tore away.
    limb(clump, [Vector((-0.17, 0.1, 0.3)), Vector((-0.2, 0.12, 0.45))], [0.075, 0.008], bark, 5)
    limb(clump, [Vector((0.02, 0.01, 0.335)), Vector((0.2, -0.1, 0.337))], [0.012, 0.004], hollow, 4)
    ball(clump, Vector((0.12, 0.2, 0.3)), (0.15, 0.12, 0.05), moss, rng, 2, 0.2)
    for x, y, z, r in ((0.25, -0.17, 0.12, 0.075), (0.30, -0.08, 0.06, 0.05)):
        limb(clump, [Vector((x, y, 0)), Vector((x, y, z))], [r * 0.3, r * 0.25], stalk, 6)
        ball(clump, Vector((x, y, z)), (r, r, r * 0.55), [cap], rng, 2, 0.05)


def log(clump, rng):
    bark, pale = material("Log bark", "83543A"), material("Cut wood", "DDB377")
    ring = material("Growth ring", "A97847")
    moss = [material(f"Stump moss {i}", color) for i, color in enumerate(("5E7436", "7C9142"))]
    path = [Vector((-0.43, 0.02, 0.17)), Vector((-0.1, -0.02, 0.18)), Vector((0.43, 0, 0.165))]
    radii = [0.185, 0.17, 0.16]
    limb(clump, path, radii, bark, 11, rng, 0.13, cap=pale)
    for end, radius, inward in ((path[0], radii[0], path[1]), (path[-1], radii[-1], path[-2])):
        growth_rings(clump, end, end - inward, radius, pale, ring)
    limb(clump, [Vector((0.08, 0, 0.27)), Vector((0.16, -0.07, 0.43))], [0.07, 0.048], bark, 7, cap=pale)
    for x, size in ((-0.22, 1.0), (0.27, 0.65)):
        ball(clump, Vector((x, 0.03, 0.33)), (0.15 * size, 0.1 * size, 0.045), moss, rng, 2, 0.25)


def stones(layout, mossy):
    def grow(clump, rng):
        greys = [material(f"Stone {i}", color) for i, color in enumerate(
            ("6F6B66", "8A857C", "A39C8E", "BDB5A3"))]
        moss = [material(f"Stump moss {i}", color) for i, color in enumerate(("5E7436", "7C9142"))]
        for index, (x, y, z, rx, ry, rz) in enumerate(layout):
            ball(clump, Vector((x, y, z)), (rx, ry, rz), greys, rng, 2, 0.24)
            if mossy and index == 0:
                ball(clump, Vector((x - rx * 0.2, y + ry * 0.15, z + rz * 0.78)),
                     (rx * 0.6, ry * 0.55, rz * 0.3), moss, rng, 2, 0.25)

    return grow


def weeds(clump, rng):
    mats = [material(f"Weed {i}", color) for i, color in enumerate(("56722F", "76913B", "A2AE4C"))]
    stem, burr = material("Weed stem", "7C8A3E"), material("Thistle head", "9B5C8F")
    seed = material("Dry seed", "D9C276")
    for index in range(46):
        angle, reach = index * 2.4, rng.uniform(0, 0.17)
        base = Vector((math.cos(angle) * reach, math.sin(angle) * reach, 0))
        lean = rng.uniform(0.12, 0.3)
        tip = base + Vector((math.cos(angle) * lean, math.sin(angle) * lean, rng.uniform(0.14, 0.42)))
        clump.blade(base, tip, rng.uniform(0.022, 0.045), rng.choice(mats), 0.08)
    for x, y, tall, head in ((-0.08, 0.03, 0.5, burr), (0.11, -0.05, 0.4, burr),
                             (0.02, 0.12, 0.56, seed), (0.14, 0.1, 0.34, seed)):
        top = Vector((x * 1.5, y * 1.5, tall))
        clump.stem(Vector((x * 0.4, y * 0.4, 0)), top, 0.012, stem)
        ball(clump, top, (0.04, 0.04, 0.052), [head], rng, 2, 0.2)


MODELS = {
    "apple-tree": tree(False),
    "pear-tree": tree(True),
    "world/stump": stump,
    "world/log": log,
    "world/weeds": weeds,
    "flora/boulder": stones([(0, 0, 0.14, 0.29, 0.25, 0.21), (0.28, 0.1, 0.07, 0.15, 0.14, 0.11),
                             (-0.24, -0.15, 0.045, 0.11, 0.1, 0.075)], True),
    "flora/flat-rock": stones([(0, 0, 0.055, 0.31, 0.24, 0.1),
                               (0.06, 0.02, 0.14, 0.18, 0.15, 0.065)], True),
    "flora/pebbles": stones([(0, 0, 0.03, 0.09, 0.075, 0.05), (0.14, 0.05, 0.02, 0.06, 0.055, 0.036),
                             (-0.11, 0.09, 0.017, 0.05, 0.055, 0.03),
                             (0.03, -0.12, 0.013, 0.042, 0.038, 0.024)], False),
}

if __name__ == "__main__":
    (assets / "world").mkdir(exist_ok=True)
    for seed, (name, grow) in enumerate(MODELS.items()):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        clump = Clump()
        grow(clump, random.Random(seed + 41))
        clump.build(name.split("/")[-1])
        bpy.ops.export_scene.gltf(filepath=str(assets / (name + ".glb")), export_format="GLB")
