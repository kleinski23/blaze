"""Export deterministic, stylized fictional plants with Blender."""

import argparse
import hashlib
import math
import random
import runpy
import sys
from dataclasses import dataclass
from pathlib import Path

import bpy

source = runpy.run_path(str(Path(__file__).with_name("model-swordsman.py")))
material, mesh, cord, point, export = (source[name] for name in ("material", "mesh", "cord", "point", "export"))


@dataclass(frozen=True)
class Variety:
    leaf: str
    young_leaf: str
    stem: str
    flower: str
    flower_light: str
    height: float
    width: float
    leaf_width: float
    branch_angle: float


VARIETIES = {
    "filipino": Variety("275640", "8CAC6B", "826C3D", "85A176", "F6E8BE", .94, .91, .82, .34),
    "hang-krarok": Variety("5E6B36", "B6AE53", "955934", "B95D21", "FFC86C", 1.06, .76, .72, .27),
    "coastal-mist": Variety("355D35", "638447", "718050", "60764B", "9BA66D", .85, .87, 1.0, .29),
    "orchard-amber": Variety("506B32", "819542", "827B4A", "748047", "B29957", .72, 1.08, 1.18, .20),
    "dusk-bloom": Variety("345442", "657F5A", "76615D", "5C6251", "8B7880", 1.0, .73, .83, .39),
}
STAGES = ("seedling", "vegetative", "flowering")


def leaf(origin, angle, length, width, rise, mat, serrated=True):
    """A folded, serrated leaflet with a raised midrib."""
    dx, dz = math.cos(angle), math.sin(angle)
    px, pz = -dz, dx
    x, y, z = origin
    vertices = []
    segments = 16
    for i in range(segments + 1):
        t = i / segments
        outline = max(.00002, math.sin(math.pi * t) ** .8 * width)
        if serrated and i % 2 == 0:
            outline *= .78
        for side in (-1, 0, 1):
            vertices.append((x + dx * length * t + px * outline * side,
                             y + rise * t + length * .035 * math.sin(math.pi * t) * (1 - abs(side)),
                             z + dz * length * t + pz * outline * side))
    faces = []
    for i in range(segments):
        for side in range(2):
            a = i * 3 + side
            faces.append((a, a + 3, a + 4, a + 1))
    obj = mesh("Serrated leaflet", vertices, faces, mat)
    obj.modifiers.new("Leaf thickness", "SOLIDIFY").thickness = .0015


def plant(name, stage, seed):
    spec = VARIETIES[name]
    digest = hashlib.sha256(f"{name}:{seed}".encode()).digest()
    rng = random.Random(int.from_bytes(digest[:8], "big"))
    foliage = [material("Mature foliage", spec.leaf, .95), material("New foliage", spec.young_leaf, .94)]
    stems = material("Stems", spec.stem, .95)
    flowers = [material("Flower shadow", spec.flower, .96), material("Flower tips", spec.flower_light, .94),
               material("Pistils", "B87A45", .96)]
    height = (0.16, 0.38, 0.64)[stage] * spec.height
    cord("Main stem", [(0, 0, 0), (.005, height * .5, 0), (0, height, 0)], .009 if stage else .004, stems)
    if stage == 0:
        for angle in (0, math.pi):
            leaf((0, height * .57, 0), angle, height * .31, height * .075, height * .025, foliage[1], False)
            leaf((0, height * .88, 0), angle + math.pi / 2, height * .42, height * .065, height * .04, foliage[0])
        return
    levels = (0, 3, 4)[stage]
    for level in range(levels):
        y = height * (.30 + .15 * level)
        sides = 3 if stage == 0 else 4
        for side in range(sides):
            angle = side * math.tau / sides + level * 1.15 + rng.uniform(-.13, .13)
            length = height * (.48 - level * .038) * spec.width * rng.uniform(.90, 1.10)
            dx, dz = math.cos(angle), math.sin(angle)
            branch_length = length * (.40 if stage else .18)
            origin = (dx * branch_length, y + branch_length * spec.branch_angle, dz * branch_length)
            cord("Branch", [(0, y, 0), (dx * branch_length * .5, y + branch_length * spec.branch_angle * .4, dz * branch_length * .5), origin], .0035 if stage else .002, stems)
            for leaflet in range(-3, 4):
                spread = leaflet * .40
                leaf(origin, angle + spread, length * (1 - abs(leaflet) * .18),
                     length * .085 * spec.leaf_width, length * .10, foliage[(level + side) % 2])
            if stage == 2 and level >= 2:
                flower_cluster(origin, length * .30, flowers, foliage[1], rng)
    if stage == 1:
        for leaflet in range(-2, 3):
            leaf((0, height * .94, 0), leaflet * .44, height * .19 * (1 - abs(leaflet) * .18),
                 height * .016 * spec.leaf_width, height * .025, foliage[1])
    if stage == 2:
        flower_cluster((0, height, 0), height * .23, flowers, foliage[1], rng)


def flower_cluster(origin, size, colors, sugar_leaf, rng):
    def oval(name, center, radii, mat):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=10, ring_count=6, location=point(*center))
        obj = bpy.context.object
        obj.name = name
        obj.scale = point(radii[0], radii[1], -radii[2])
        obj.data.materials.append(mat)
        for face in obj.data.polygons:
            face.use_smooth = True

    x, y, z = origin
    oval("Flower core", (x, y + size * .52, z), (size * .28, size * .57, size * .28), colors[0])
    hairs, hair_faces = [], []
    for i in range(32):
        t = (i + .5) / 32
        angle = i * 2.39996 + rng.uniform(-.12, .12)
        radius = size * (.09 + .23 * math.sin(math.pi * t) ** .7)
        dx, dz = math.cos(angle), math.sin(angle)
        bx, by, bz = x + dx * radius, y + size * (.12 + t * .88), z + dz * radius
        bract_vertices = [(bx, by - size * .12, bz)]
        for j in range(6):
            a = j * math.tau / 6
            bract_vertices.append((bx + math.cos(a) * size * .075, by, bz + math.sin(a) * size * .075))
        bract_vertices.append((bx + dx * size * .035, by + size * .19, bz + dz * size * .035))
        bract_faces = [(0, (j + 1) % 6 + 1, j + 1) for j in range(6)]
        bract_faces += [(j + 1, (j + 1) % 6 + 1, 7) for j in range(6)]
        mesh("Tapered flower bract", bract_vertices, bract_faces, colors[i % 2])
        if i % 2 == 0:
            # Paired copper pistils break up the surface without adding texture maps.
            for sign in (-1, 1):
                start = len(hairs)
                width = size * .008
                length = size * rng.uniform(.19, .28)
                tx, tz = -dz * sign, dx * sign
                hairs.extend([(bx - tx * width, by, bz - tz * width),
                              (bx + tx * width, by, bz + tz * width),
                              (bx + dx * length * .65 + tx * length * .4, by + length, bz + dz * length * .65 + tz * length * .4)])
                hair_faces.append((start, start + 1, start + 2))
    hair_mesh = mesh("Flower pistils", hairs, hair_faces, colors[2])
    hair_mesh.modifiers.new("Pistil thickness", "SOLIDIFY").thickness = size * .006
    for i in range(5):
        angle = i * math.tau / 5 + rng.uniform(-.15, .15)
        leaf((x, y + size * (.22 + i * .12), z), angle, size * .55, size * .045,
             size * .15, sugar_leaf)


def bed_model(name, stage, seed):
    plant(name, stage, seed)
    bpy.ops.object.select_all(action="SELECT")
    bpy.context.view_layer.objects.active = bpy.context.selected_objects[0]
    bpy.ops.object.convert(target="MESH")
    bpy.ops.object.join()
    obj = bpy.context.object
    # Keep the same triangle budget as the other bed models, even in bunches.
    triangles = sum(len(p.vertices) - 2 for p in obj.data.polygons)
    if triangles > 5000:
        reduce = obj.modifiers.new("Bed detail", "DECIMATE")
        reduce.ratio = 5000 / triangles
        bpy.ops.object.modifier_apply(modifier=reduce.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--variety", choices=VARIETIES, action="append", help="Generate only this variety; repeat to select more.")
    parser.add_argument("--stage", choices=STAGES, action="append", help="Generate only this stage; repeat to select more.")
    parser.add_argument("--seed", type=int, default=0, help="Variant seed; nonzero seeds get a filename suffix.")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:])
    args.output.mkdir(parents=True, exist_ok=True)
    suffix = f"-v{args.seed}" if args.seed else ""
    for name in args.variety or VARIETIES:
        for stage_name in args.stage or STAGES:
            stage = STAGES.index(stage_name)
            # model-crops.py makes every bed seedling.
            if stage_name == "seedling" and args.output.name == "crops":
                continue
            if stage_name == "vegetative" and args.output.name == "crops":
                stage_name = "young"
            build = bed_model if args.output.name == "crops" else plant
            export(args.output, f"{name}-{stage_name}{suffix}", lambda: build(name, stage, args.seed), join=True)


if __name__ == "__main__":
    main()
