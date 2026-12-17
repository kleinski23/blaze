"""The cook's tools and tableware, one mesh each, coloured by vertex.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-cookware.py

Coordinates are the game's: y up. Held tools start at the grip (the origin) and run up y
with their working face towards +z. Dishes stand on the origin.
"""
import math
import random
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

root = Path(__file__).parent.parent
out = root / 'assets/farm/tools/cookware'
preview = root / 'web/workspace/concepts/tools/cookware.png'
out.mkdir(parents=True, exist_ok=True)
preview.parent.mkdir(parents=True, exist_ok=True)

WOOD, DARK_WOOD, STEEL, BRASS = '9A6235', '5E3A22', 'A7ADB0', 'C99A48'
CREAM, BLUE_RIM, TERRACOTTA, BROTH, STRAW, STRAW_DARK = 'EFE3C6', '3F6E82', 'B4583A', 'D08A2E', 'D2AC5E', 'A57C38'
bpy.ops.wm.read_factory_settings(use_empty=True)
parts = []


def at(x, y, z):
    return (x, -z, y)


def linear(code):
    channels = (int(code[i:i + 2], 16) / 255 for i in (0, 2, 4))
    return [c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4 for c in channels] + [1]


material = bpy.data.materials.new('Vertex paint')
material.use_nodes = True
tree = material.node_tree
colour = tree.nodes.new('ShaderNodeVertexColor')
colour.layer_name = 'Col'
tree.links.new(colour.outputs['Color'], tree.nodes['Principled BSDF'].inputs['Base Color'])
tree.nodes['Principled BSDF'].inputs['Roughness'].default_value = .55


def add(name, verts, faces, code, smooth=True):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([at(*v) for v in verts], [], faces)
    mesh.update()
    paint = mesh.color_attributes.new('Col', 'FLOAT_COLOR', 'CORNER')
    for item in paint.data:
        item.color = linear(code)
    for face in mesh.polygons:
        face.use_smooth = smooth
    mesh.materials.append(material)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    parts.append(obj)
    return obj


def tube(points, radii, code, sides=10):
    """A rounded rod through `points`, as thick at each as `radii` says."""
    points = [Vector(p) for p in points]
    verts, faces = [], []
    for i, (point, radius) in enumerate(zip(points, radii)):
        along = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
        side = along.cross(Vector((0, 0, 1)))
        if side.length < 1e-4:
            side = along.cross(Vector((1, 0, 0)))
        side.normalize()
        other = along.cross(side)
        for k in range(sides):
            a = k / sides * math.tau
            verts.append(tuple(point + (side * math.cos(a) + other * math.sin(a)) * radius))
    for i in range(len(points) - 1):
        for k in range(sides):
            a, b = i * sides + k, i * sides + (k + 1) % sides
            faces.append((a, b, b + sides, a + sides))
    faces.append(tuple(range(sides))[::-1])
    faces.append(tuple(range(len(verts) - sides, len(verts))))
    add('Tube', verts, faces, code)


def lathe(profile, code, centre=(0, 0, 0), stretch=1.0, axis='y', sides=28):
    """Turns (radius, height) pairs about an upright, or about +z for a cup that faces up
    when the tool is held out."""
    cx, cy, cz = centre
    verts, faces = [], []
    for radius, height in profile:
        for k in range(sides):
            a = k / sides * math.tau
            u, v = radius * math.cos(a), radius * math.sin(a) * stretch
            verts.append((cx + u, cy + height, cz + v) if axis == 'y' else (cx + u, cy + v, cz + height))
    for i in range(len(profile) - 1):
        for k in range(sides):
            a, b = i * sides + k, i * sides + (k + 1) % sides
            faces.append((a, b, b + sides, a + sides))
    add('Turned', verts, faces, code)


def slab(cx, cy, cz, w, h, d, code, bevel=.004):
    verts = [(cx + x * w / 2, cy + y * h / 2, cz + z * d / 2)
             for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    obj = add('Slab', verts, faces, code, smooth=False)
    if bevel:
        mod = obj.modifiers.new('bevel', 'BEVEL')
        mod.width = bevel
        mod.segments = 2


def handle(length, code=WOOD):
    tube([(0, -.07, 0), (0, -.055, 0), (0, .02, 0), (0, length, 0)],
         [.006, .019, .016, .012], code)
    tube([(0, -.028, 0), (0, -.014, 0)], [.0195, .0195], BRASS)


def turner():
    handle(.1)
    tube([(0, .1, 0), (0, .2, -.004), (0, .27, .002)], [.008, .007, .007], STEEL)
    for x in (-.052, -.018, .018, .052):
        slab(x, .325, 0, .016 if abs(x) < .03 else .02, .1, .007, STEEL, .003)
    slab(0, .277, 0, .12, .022, .008, STEEL)
    slab(0, .383, 0, .128, .024, .006, STEEL)


def ladle():
    handle(.12)
    tube([(0, .12, 0), (0, .26, -.012), (0, .33, -.03), (0, .355, -.038)], [.009, .008, .008, .008], STEEL)
    cup = [(.002, -.05), (.03, -.045), (.052, -.025), (.062, .004), (.066, .006), (.056, -.02), (.028, -.04), (.002, -.043)]
    lathe(cup, STEEL, (0, .41, 0), axis='z')


def fan():
    """A woven rush fan on a stick."""
    handle(.08, DARK_WOOD)
    cy, rx, ry, step = .2, .105, .115, .019
    for i in range(-5, 6):
        for j in range(-6, 7):
            x, y = i * step, j * step
            if (x / rx) ** 2 + (y / ry) ** 2 <= .95:
                over = (i + j) % 2
                slab(x, cy + y, .002 if over else -.002, step * 1.02, step * .9, .006,
                     STRAW if over else STRAW_DARK, 0)
    ring = [(rx * math.cos(a), cy + ry * math.sin(a), 0) for a in (k / 36 * math.tau for k in range(37))]
    tube(ring, [.0085] * len(ring), DARK_WOOD, 8)


def plate():
    lathe([(.001, .004), (.095, .004), (.105, .006), (.145, .026), (.15, .024), (.112, .0), (.001, 0)], CREAM)
    lathe([(.128, .0185), (.138, .0228), (.139, .0222), (.129, .0179)], BLUE_RIM)


def bowl():
    lathe([(.001, 0), (.055, 0), (.06, .012), (.095, .035), (.115, .078), (.118, .092), (.109, .092),
           (.104, .075), (.082, .038), (.05, .02), (.001, .016)], TERRACOTTA)
    lathe([(.111, .093), (.119, .093), (.117, .097), (.11, .096)], CREAM)
    lathe([(.001, .074), (.06, .072), (.103, .07)], BROTH)
    random.seed(4)
    for _ in range(7):
        a, r = random.random() * math.tau, random.random() * .07
        lathe([(.001, .008), (.012, .005), (.014, 0)], random.choice(('6F8F35', 'D9552B', 'EBCB8A')),
              (r * math.cos(a), .071, r * math.sin(a)), sides=8)


def spoon():
    handle(.03, DARK_WOOD)
    tube([(0, .03, 0), (0, .1, -.008), (0, .14, -.006)], [.008, .006, .006], WOOD)
    lathe([(.001, -.012), (.02, -.008), (.028, .004), (.031, .005), (.024, -.006), (.001, -.008)],
          WOOD, (0, .166, 0), stretch=1.35, axis='z', sides=20)


def fork():
    handle(.03, DARK_WOOD)
    tube([(0, .03, 0), (0, .1, -.006), (0, .128, 0)], [.006, .0045, .006], STEEL, 8)
    slab(0, .134, 0, .036, .016, .006, STEEL, .002)
    for i in range(4):
        x = -.0138 + i * .0092
        tube([(x, .138, 0), (x, .16, -.004), (x, .182, .004)], [.0033, .003, .001], STEEL, 6)


def morsel():
    """A flaked piece of cooked fish."""
    random.seed(11)
    rings, sides = 5, 9
    verts, faces = [], []
    for i in range(rings):
        lat = -math.pi / 2 + math.pi * i / (rings - 1)
        for k in range(sides):
            a = k / sides * math.tau
            r = .03 * (.75 + random.random() * .45)
            verts.append((r * math.cos(lat) * math.cos(a), r * .65 * math.sin(lat), r * math.cos(lat) * math.sin(a)))
    for i in range(rings - 1):
        for k in range(sides):
            a, b = i * sides + k, i * sides + (k + 1) % sides
            faces.append((a, b, b + sides, a + sides))
    add('Morsel', verts, faces, 'E2B877', smooth=False)


made = []
for index, build in enumerate((turner, ladle, fan, plate, bowl, spoon, fork, morsel)):
    parts.clear()
    build()
    bpy.ops.object.select_all(action='DESELECT')
    for obj in parts:
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        for mod in list(obj.modifiers):
            bpy.ops.object.modifier_apply(modifier=mod.name)
    bpy.ops.object.join()
    joined = bpy.context.object
    joined.name = build.__name__
    bpy.ops.export_scene.gltf(filepath=str(out / f'{build.__name__}.glb'), use_selection=True,
                              export_format='GLB', export_vertex_color='ACTIVE',
                              export_all_vertex_colors=True)
    made.append(joined)

# A contact sheet, laid out in a row of four by two.
for index, obj in enumerate(made):
    obj.location = at((index % 4) * .38 - .57, .3 if index < 4 else -.28, 0)
    if obj.name in ('plate', 'bowl', 'morsel'):
        obj.rotation_euler.x = math.radians(55)
        if obj.name == 'morsel':
            obj.scale = (3, 3, 3)
scene = bpy.context.scene
camera = bpy.data.objects.new('Camera', bpy.data.cameras.new('Camera'))
camera.data.type = 'ORTHO'
camera.data.ortho_scale = 1.8
camera.location = at(0, .1, 4)
camera.rotation_euler = (math.pi / 2, 0, 0)
scene.collection.objects.link(camera)
scene.camera = camera
for energy, angle in ((3.0, (math.radians(50), math.radians(-30), 0)), (1.2, (math.radians(70), math.radians(50), 0))):
    lamp = bpy.data.objects.new('Sun', bpy.data.lights.new('Sun', 'SUN'))
    lamp.data.energy = energy
    lamp.rotation_euler = angle
    scene.collection.objects.link(lamp)
scene.world = bpy.data.worlds.new('World')
scene.world.use_nodes = True
background = scene.world.node_tree.nodes['Background']
background.inputs['Color'].default_value = (.55, .5, .42, 1)
background.inputs['Strength'].default_value = .8
scene.view_settings.view_transform = 'Standard'
scene.render.resolution_x, scene.render.resolution_y = 1200, 850
scene.render.filepath = str(preview)
bpy.ops.render.render(write_still=True)

# Backpack icons: each dish as it is served.
for obj in made:
    obj.hide_render = True
    obj.location, obj.rotation_euler = (0, 0, 0), (0, 0, 0)
before = set(bpy.data.objects)
bpy.ops.import_scene.gltf(filepath=str(root / 'assets/farm/catch/mackerel.glb'))
fish = next(o for o in set(bpy.data.objects) - before if o.type == 'MESH')
world = fish.matrix_world.copy()
fish.parent = None
fish.matrix_world = Matrix.Rotation(math.pi / 2, 4, 'Z') @ world
size = max(fish.dimensions)
fish.scale *= .24 / size
bpy.context.view_layer.update()
centre = sum((fish.matrix_world @ Vector(c) for c in fish.bound_box), Vector()) / 8
fish.location -= centre - Vector(at(0, .045, 0))
camera.data.ortho_scale = .34
camera.location = at(0, 2.3, 3.2)
camera.rotation_euler = (math.radians(55), 0, 0)
scene.render.film_transparent = True
scene.render.resolution_x = scene.render.resolution_y = 128
scene.render.image_settings.file_format = 'WEBP'
scene.render.image_settings.color_mode = 'RGBA'
for name, dish in (('grill', 'plate'), ('soup', 'bowl')):
    for obj in made:
        obj.hide_render = obj.name != dish
    fish.hide_render = dish != 'plate'
    scene.render.filepath = str(root / f'assets/farm/ui/meal-{name}.webp')
    bpy.ops.render.render(write_still=True)
