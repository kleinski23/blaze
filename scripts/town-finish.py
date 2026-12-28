"""Surface grain, contact shading and planting for the village exteriors."""
import math

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree


def grain():
    # Periodic noise at three scales, stretched along the grain on timber faces.
    rng = np.random.default_rng(72)
    size = 128
    tone = np.full((size, size), 0.88)
    for cells, weight in ((8, 0.05), (32, 0.054), (128, 0.037)):
        field = rng.standard_normal((cells, cells))
        axis = np.arange(size) * cells / size
        lo = axis.astype(int)
        hi = (lo + 1) % cells
        t = axis - lo
        rows = field[:, lo] * (1-t) + field[:, hi] * t
        tone += weight * (rows[lo] * (1-t[:, None]) + rows[hi] * t[:, None])
    pixels = np.ones((size, size, 4), dtype=np.float32)
    pixels[:, :, :3] = np.clip(tone, 0.48, 1)[:, :, None]
    image = bpy.data.images.new("Village grain", size, size, alpha=False)
    image.pixels.foreach_set(pixels.ravel())
    image.pack()
    return image


def texture(k, name):
    mesh = bpy.data.objects[name].data
    uv = mesh.uv_layers.new(name="Grain")
    paint = mesh.color_attributes["Color"]
    nodes = mesh.materials["Flora paint"].node_tree
    tint = next(node for node in nodes.nodes if node.type == "VERTEX_COLOR")
    tex = nodes.nodes.new("ShaderNodeTexImage")
    tex.image = grain()
    mix = nodes.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs[0].default_value = 1
    nodes.links.new(tex.outputs[0], mix.inputs[6])
    nodes.links.new(tint.outputs[0], mix.inputs[7])
    nodes.links.new(mix.outputs[2], nodes.nodes["Principled BSDF"].inputs["Base Color"])

    # Keep highlights on metal and light from windows intact.
    tree = BVHTree.FromPolygons(k.c.points, k.c.faces)
    directions = [Vector((math.cos(i*math.pi/4), math.sin(i*math.pi/4), 0.85)).normalized()
                  for i in range(8)]
    for poly, slot in zip(mesh.polygons, k.c.slots):
        mat = k.c.mats[slot]
        if not mat["matte"]:
            continue
        normal = poly.normal
        axis = max(range(3), key=lambda i: abs(normal[i]))
        u, v = [i for i in range(3) if i != axis]
        wood = mat in k.timber or mat in k.plank
        if wood:
            points = [k.c.points[i] for i in poly.vertices]
            spans = [max(p[i] for p in points) - min(p[i] for p in points) for i in (u, v)]
            if spans[1] > spans[0]:
                u, v = v, u
        rays = [d for d in directions if d.dot(normal) > 0.05]
        for index in poly.loop_indices:
            p = mesh.vertices[mesh.loops[index].vertex_index].co
            uv.data[index].uv = (p[u]*0.49, p[v]*(3.8 if wood else 0.72))
            origin = p + normal*0.016
            blocked = sum(tree.ray_cast(origin, d, 0.36)[0] is not None for d in rays)
            shade = 1.12 - 0.42*blocked/max(1, len(rays)) - 0.18*max(0, 1-p.z*3)
            color = paint.data[index].color
            paint.data[index].color = (*(min(1, c*shade) for c in color[:3]), 1)


# The mark `grain.wesl` reads off a board or log laid along a wall, whose grain runs with it.
LYING = 0.875


def finer(k, most=0.42):
    """Cuts broad walls into small squares, so that the shade `shade` gives each corner stays by it."""
    c = k.c
    faces, slots = [], []
    for face, slot in zip(c.faces, c.slots):
        corners = [Vector(c.points[i]) for i in face]
        across = down = 1
        if len(corners) == 4 and c.mats[slot]["matte"]:
            across = math.ceil(min((corners[1]-corners[0]).length, (corners[2]-corners[3]).length) / most)
            down = math.ceil(min((corners[3]-corners[0]).length, (corners[2]-corners[1]).length) / most)
        # Only walls: a long thin board has its ends to go by.
        if min(across, down) < 2:
            faces.append(face)
            slots.append(slot)
            continue
        at = lambda u, v: corners[0].lerp(corners[1], u).lerp(corners[3].lerp(corners[2], u), v)
        for i in range(across):
            for j in range(down):
                start = len(c.points)
                c.points += [tuple(at(u / across, v / down)) for u, v in ((i, j), (i+1, j), (i+1, j+1), (i, j+1))]
                faces.append(range(start, start + 4))
                slots.append(slot)
    c.faces, c.slots = faces, slots


def shade(k, name):
    """Darkens corners and feet, and marks the wood whose grain runs level. The game brings the grain."""
    mesh = bpy.data.objects[name].data
    paint = mesh.color_attributes["Color"]
    tree = BVHTree.FromPolygons(k.c.points, k.c.faces)
    directions = [Vector((math.cos(i*math.pi/4), math.sin(i*math.pi/4), 0.85)).normalized() for i in range(8)]
    wooden = [*k.timber, *k.plank, *getattr(k, "bark", [])]
    for poly, slot in zip(mesh.polygons, k.c.slots):
        mat = k.c.mats[slot]
        if not mat["matte"]:
            continue
        normal = poly.normal
        points = [mesh.vertices[i].co for i in poly.vertices]
        lie = max(math.hypot(a.x-b.x, a.y-b.y) for a in points for b in points)
        rise = max(p.z for p in points) - min(p.z for p in points)
        level = LYING if mat in wooden and lie > rise * 1.6 else 1
        rays = [d for d in directions if d.dot(normal) > 0.05]
        for index in poly.loop_indices:
            p = mesh.vertices[mesh.loops[index].vertex_index].co
            origin = p + normal*0.016
            blocked = sum(tree.ray_cast(origin, d, 0.36)[0] is not None for d in rays)
            dark = 1.10 - 0.36*blocked/max(1, len(rays)) - 0.16*max(0, 1-p.z*3)
            color = paint.data[index].color
            paint.data[index].color = (*(min(1, c*dark) for c in color[:3]), level)


def flowers(k, x, z, y, hue, width=0.5):
    rng = k.rng
    if y == 0:
        for i in range(6):
            k.c.gem(Vector((x+width*(i/5-0.5), -z, 0.085)), (0.136,0.126,0.115),
                    k.pick(k.ivy),rng,0.19)
    for i in range(9):
        root = Vector((x+width*(i/8-0.5), -z+rng.uniform(-0.09,0.09), y))
        tip = root + Vector((rng.uniform(-0.055,0.055), -0.05, rng.uniform(0.14,0.34)))
        k.c.stem(root, tip, 0.009, k.pick(k.ivy))
        k.c.blade(root, tip+Vector((0.1,0.02,-0.05)), 0.057, k.pick(k.leaf))
        k.c.head(tip, rng.uniform(0.073,0.108), 6, k.bloom[hue if i%4 else 1], k.brass)


def garden(k, name):
    # Left and right flower beds, front vine above the doorway, flowering climbers on the east wall.
    beds, vine, climber = {
        "mayor": ([(1.59,0)], (-1.86,-0.42,2.25,1.82,2), None),
        "police": ([(-1.34,3),(1.35,1)], None, None),
        "hospital": ([(-1.5,1),(1.29,2)], (-1.8,-1.05,2.51,1.27,1), None),
        "general-store": ([(-1.64,0)], None, (1.97,-1.02,2.31,0)),
        "tool-house": ([(-1.73,3)], (-1.78,-0.59,2.14,1.26,3), None),
        "pub": ([(1.64,0)], (0.31,1.78,2.19,1.54,0), None),
        "church": ([(-1.48,1),(1.48,1)], (0.83,1.76,2.18,1.36,1), None),
        "museum": ([(-2.08,1),(2.08,3)], None, None),
        "bakery": ([(-1.77,3)], (-0.46,0.83,2.42,1.34,3), None),
        "florist": ([(0.36,0),(1.48,3)], (-1.85,-0.45,2.28,1.43,2), None),
        "inn": ([(-1.21,0),(1.21,3)], (-1.85,1.85,2.18,1.81,3), None),
        "goods": ([(-1.51,3)], None, (1.94,-0.91,2.45,3)),
    }[name]
    for x, hue in beds:
        flowers(k,x,1.73,0,hue,0.65)
    if vine:
        left,right,y,z,hue = vine
        k.swag((left,y,z),(right,y,z),(0,0,1),bloom=hue)
        for i in range(5):
            x = left+(right-left)*(i+0.5)/5
            length = k.rng.uniform(0.21,0.64)
            k.creeper([(x,y,z),(x+0.055,y-length,z+0.04)],(0,0,1),bloom=hue,thick=52)
            flowers(k,x,z+0.08,y-length-0.14,hue,0.12)
    if climber:
        x,z,height,hue = climber
        k.creeper([(x,0,z),(x,0.7,z+0.12),(x,1.47,z),(x,height,z+0.14)],
                  (1,0,0),spread=0.19,bloom=hue)
        for i in range(5):
            y = 0.38 + 0.42*i
            flowers(k,x+0.1,z+0.11,y-0.14,hue,0.16)
