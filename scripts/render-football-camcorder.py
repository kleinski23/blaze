"""The camcorder a goal is shown again on, lying on a bench by the pitch with its screen folded out
square to its side. The view comes slowly round to face the screen, and in until it fills the window.
Run with Blender:

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-football-camcorder.py

It writes one file for a wide window and one for an upright one. In each are the length of a header,
the header (where the corners of the screen are in every picture, and how long each picture is) and
the pictures. `football-replay.js` shows them, with the match on the screen. Add `-- --quick` for a
rough look at a few of them, in the folder given after it.
"""
import json
import math
import sys
import tempfile
from pathlib import Path

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Matrix, Vector

OUT = Path(__file__).resolve().parents[1] / "assets/farm/football"
# The screen, in hundredths, on its own lid.
SCREEN = (500, 281.25)
FRAMES = 60
# Name, size, how far off it starts, and whether it is for an upright window.
KINDS = [("turn-wide", (960, 540), 16.6, False), ("turn-tall", (540, 1170), 18.5, True)]
FIELD = math.radians(40)
QUICK = "--quick" in sys.argv


def material(name, colour, metal=0.0, rough=0.5, coat=0.0, grain=0.0):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    tree = made.node_tree
    shader = tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (*colour, 1)
    shader.inputs["Metallic"].default_value = metal
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Coat Weight"].default_value = coat
    if grain:
        noise = tree.nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 26
        bump = tree.nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = grain
        bump.inputs["Distance"].default_value = 0.02
        tree.links.new(noise.outputs["Fac"], bump.inputs["Height"])
        tree.links.new(bump.outputs["Normal"], shader.inputs["Normal"])
    return made


def rounded(left, top, right, bottom, radius):
    points = []
    corners = [(right - radius, top + radius, -90), (right - radius, bottom - radius, 0),
               (left + radius, bottom - radius, 90), (left + radius, top + radius, 180)]
    for x, y, start in corners:
        for step in range(13):
            turn = math.radians(start + 7.5 * step)
            points.append((x + radius * math.cos(turn), y + radius * math.sin(turn)))
    return points


def plate(outlines, front, back, bevel, look):
    """A flat piece between two depths. Any outline after the first is a hole in it."""
    curve = bpy.data.curves.new("plate", "CURVE")
    curve.dimensions = "2D"
    curve.fill_mode = "BOTH"
    for outline in outlines:
        spline = curve.splines.new("POLY")
        spline.points.add(len(outline) - 1)
        for point, (x, y) in zip(spline.points, outline):
            point.co = (x / 100, -y / 100, 0, 1)
        spline.use_cyclic_u = True
    curve.extrude = (front - back) / 200 - bevel / 100
    curve.bevel_depth = bevel / 100
    curve.offset = -bevel / 100
    curve.bevel_resolution = 5
    made = bpy.data.objects.new("plate", curve)
    made.location.z = (front + back) / 200
    curve.materials.append(look)
    bpy.context.collection.objects.link(made)
    return made


def turned(profile, start, way, look, ribs=0):
    """Something round about an axis across the picture: (along, radius) from `start`."""
    sides = 144
    vertices, faces = [], []
    way = Vector((way[0], -way[1], 0)).normalized()
    side = Vector((-way.y, way.x, 0))
    origin = Vector((start[0] / 100, -start[1] / 100, start[2] / 100))
    for along, radius in profile:
        for step in range(sides):
            turn = math.tau * step / sides
            wide = radius - (ribs if step % 4 < 2 else 0)
            vertices.append(origin + way * along / 100
                            + (side * math.cos(turn) + Vector((0, 0, 1)) * math.sin(turn)) * wide / 100)
    for ring in range(len(profile) - 1):
        for step in range(sides):
            after = (step + 1) % sides
            faces.append((ring * sides + step, ring * sides + after,
                          (ring + 1) * sides + after, (ring + 1) * sides + step))
    faces.append(tuple(range(sides)))
    faces.append(tuple(range((len(profile) - 1) * sides, len(profile) * sides)))
    mesh = bpy.data.meshes.new("turned")
    mesh.from_pydata(vertices, [], faces)
    mesh.materials.append(look)
    made = bpy.data.objects.new("turned", mesh)
    bpy.context.collection.objects.link(made)
    bpy.context.view_layer.objects.active = made
    made.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(32))
    made.select_set(False)
    return made


def box(low, high, bevel, look, segments=6):
    """A block between two corners, its edges rounded."""
    low, high = Vector(low), Vector(high)
    bpy.ops.mesh.primitive_cube_add(size=1, location=(low + high) / 2)
    made = bpy.context.object
    made.scale = high - low
    bpy.ops.object.transform_apply(location=False, rotation=False)
    made.data.materials.append(look)
    round_off = made.modifiers.new("bevel", "BEVEL")
    round_off.width, round_off.segments = bevel, segments
    round_off.limit_method = "NONE"
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(40))
    return made


def barrel(profile, at, look, ribs=0.0):
    """Round about the way the lens looks: (how far along, radius)."""
    made = turned([(along * 100, radius * 100) for along, radius in profile],
                  (at[0] * 100, -at[1] * 100, at[2] * 100), (1, 0), look, ribs * 100)
    return made


def print_on(words, at, size, look, middle=False):
    """Lettering on the side the screen folds out of."""
    text = bpy.data.curves.new("print", "FONT")
    text.body, text.size, text.extrude = words, size, 0.012
    text.offset = size * 0.018
    if middle:
        text.align_x = "CENTER"
    text.materials.append(look)
    made = bpy.data.objects.new("print", text)
    bpy.context.collection.objects.link(made)
    made.location = at
    return made


def body(looks):
    """The camcorder itself. Its lens looks along -X, up is Y, and the screen folds out of +Z."""
    silver, dark, rubber, chrome, glass, white, lamp, red = looks
    # The shell over the top, the front the screen hangs on, the foot, and the dark side between.
    box((-3.7, 0.55, -2.3), (4.6, 3.1, 2.3), 0.85, silver, 10)
    box((-3.7, -3.1, -2.28), (-1.75, 1.3, 2.28), 0.5, silver, 8)
    box((-3.6, -3.2, -2.25), (4.6, -2.55, 2.25), 0.25, silver)
    box((-3.4, -2.9, -2.15), (4.55, 1.5, 2.02), 0.12, dark)
    box((4.2, -2.9, -2.1), (4.9, 2.7, 2.1), 0.3, dark)
    # What the screen covers when it is shut: rows of buttons with their names.
    for row, names in enumerate([("DISPLAY", "DATA", "SEARCH"), ("EFFECT", "FADER", "TITLE"), ("INDEX", "MEMORY", "MENU")]):
        for column, name in enumerate(names):
            x, y = -1.05 + column * 1.5, 0.0 - row * 0.92
            box((x, y - 0.2, 2.0), (x + 1.05, y + 0.1, 2.13), 0.06, rubber if (row, column) != (2, 2) else silver, 4)
            print_on(name, (x + 0.52, y + 0.2, 2.03), 0.24, white, middle=True)
    for across in range(7):
        for down in range(7):
            if (across - 3) ** 2 + (down - 3) ** 2 < 11:
                x, y = 3.45 + across * 0.12, -0.05 - down * 0.12
                box((x, y, 1.98), (x + 0.06, y + 0.06, 2.03), 0.02, chrome, 2)
    # On the shell: its name, a slide switch and a button.
    print_on("VALLEY", (1.55, 1.52, 2.31), 0.70, dark)
    print_on("PV-98", (0.3, 1.54, 2.31), 0.36, red)
    box((-1.5, 1.25, 2.2), (-0.65, 1.55, 2.36), 0.1, dark)
    box((-1.45, 1.28, 2.3), (-1.1, 1.52, 2.46), 0.06, chrome)
    print_on("NIGHT", (-1.5, 1.68, 2.28), 0.24, dark)
    # Along the top: lit buttons, a shoe for a lamp and the zoom.
    box((-2.7, 2.95, 0.35), (2.2, 3.17, 1.15), 0.08, dark)
    for step in range(7):
        x = -2.45 + step * 0.64
        box((x, 3.1, 0.55), (x + 0.42, 3.2, 0.95), 0.05, lamp)
    box((-1.6, 3.0, -1.1), (0.4, 3.3, -0.1), 0.05, dark)
    box((-1.5, 3.25, -0.9), (0.3, 3.38, -0.75), 0.02, chrome)
    box((-1.5, 3.25, -0.45), (0.3, 3.38, -0.3), 0.02, chrome)
    box((2.5, 3.0, -1.6), (3.7, 3.3, -0.4), 0.12, rubber)
    # The viewfinder, and the battery under it.
    box((1.9, 2.35, -1.25), (5.6, 4.15, 1.25), 0.32, dark)
    box((2.1, 2.9, 1.2), (3.4, 3.6, 1.28), 0.03, rubber)
    print_on("COLOR VIEWFINDER", (3.5, 3.15, 1.27), 0.2, white)
    barrel([(0, 0.72), (0.25, 0.80), (0.95, 1.12), (1.05, 1.08), (0.9, 0.86), (0.4, 0.62)], (5.5, 3.2, 0), rubber)
    barrel([(0, 0.6), (0.05, 0.6)], (5.93, 3.2, 0), glass)
    box((4.75, -2.95, -1.75), (7.3, 1.75, 1.75), 0.28, dark)
    box((5.2, -2.96, -1.76), (5.25, 1.76, 1.76), 0.01, rubber, 1)
    print_on("Li-ion  7.2V", (5.55, 0.9, 1.76), 0.32, white)
    box((4.8, 1.95, -2.0), (5.0, 2.25, -1.7), 0.05, red)
    # The lens, looking away from whoever holds it.
    at = (0, 0.75, 0)
    barrel([(-5.9, 2.0), (-5.75, 2.12), (-3.4, 2.2)], at, silver)
    barrel([(-4.15, 2.23), (-4.0, 2.26), (-3.9, 2.23)], at, chrome)
    barrel([(-7.0, 2.05), (-6.9, 2.16), (-5.95, 2.16), (-5.85, 2.05)], at, dark, 0.05)
    barrel([(-7.3, 1.95), (-7.25, 2.02), (-7.0, 2.02)], at, chrome)
    barrel([(-7.32, 1.7), (-7.2, 1.7)], at, glass)


def lid(dark, rubber, chrome, white, glass):
    """The screen on its lid, flat: the hole's top left is at nothing, and it faces +Z."""
    wide, high = SCREEN
    hole = rounded(0, 0, wide, high, 6)
    plate([rounded(-126, -62, wide + 80, high + 66, 26), rounded(-9, -9, wide + 9, high + 9, 12)], 0, -44, 9, dark)
    plate([rounded(-10, -10, wide + 10, high + 10, 12), hole], -6, -30, 3, rubber)
    plate([rounded(-14, -14, wide + 14, high + 14, 6)], -12, -20, 0, glass)
    # Its own buttons, down the outside edge, with their names on end.
    for name, top in (("LCD BRIGHT", 6), ("VOLUME", 158)):
        plate([rounded(-60, top, -34, top + 116, 12.9)], -1, -10, 2, rubber)
        for end in (top + 6, top + 62):
            plate([rounded(-57, end, -37, end + 48, 9.9)], 7, -10, 4, dark)
        words = print_on(name, (-0.70, -(top + 58) / 100, 0.01), 0.155, white, middle=True)
        words.rotation_euler.z = math.pi / 2
    for step in range(7):
        plate([rounded(-112, 104 + step * 9, -94, 109 + step * 9, 2)], 8, -10, 1, rubber)
    for x, y in ((-104, -40), (wide + 58, -40), (-104, high + 44), (wide + 58, high + 44)):
        plate([rounded(x - 8, y - 8, x + 8, y + 8, 7.9)], 2, -10, 2, chrome)
        plate([rounded(x - 5, y - 1.2, x + 5, y + 1.2, 1)], 3, -10, 0, rubber)
    print_on("VALLEY", (wide / 200, -(high + 50) / 100, 0.01), 0.24, white, middle=True)


def bench():
    """What it lies on."""
    wood = material("wood", (0.33, 0.17, 0.075), 0, 0.55)
    tree = wood.node_tree
    where = tree.nodes.new("ShaderNodeTexCoord")
    stretch = tree.nodes.new("ShaderNodeMapping")
    stretch.inputs["Scale"].default_value = (2.2, 2.2, 0.16)
    noise = tree.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 2.4
    noise.inputs["Detail"].default_value = 8
    ramp = tree.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[0].color = 0.3, (0.16, 0.07, 0.028, 1)
    ramp.color_ramp.elements[1].position, ramp.color_ramp.elements[1].color = 0.72, (0.50, 0.29, 0.14, 1)
    tree.links.new(where.outputs["Object"], stretch.inputs["Vector"])
    tree.links.new(stretch.outputs["Vector"], noise.inputs["Vector"])
    tree.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    tree.links.new(ramp.outputs["Color"], tree.nodes["Principled BSDF"].inputs["Base Color"])
    for step in range(4):
        x = -13 + step * 6.2
        box((x, -4.2, -60), (x + 6.0, -3.22, 60), 0.18, wood)


def far_off(hills=4):
    """The ground and the village, out of focus, down -X."""
    grass = material("grass", (0.10, 0.24, 0.035), 0, 0.9)
    box((-140, -30, -160), (60, -29, 160), 0.1, grass, 1)
    meadow = material("meadow", (0.22, 0.40, 0.10), 0, 0.9)
    box((-142, -40, -160), (-138, hills - 24, 160), 0.1, meadow, 1)
    for name, x, y, high in (("hills.jpg", -139, hills, 62), ("village.png", -120, -8, 46)):
        picture = bpy.data.images.load(str(OUT / name))
        far = bpy.data.materials.new(name)
        far.use_nodes = True
        nodes = far.node_tree
        shader = nodes.nodes["Principled BSDF"]
        image = nodes.nodes.new("ShaderNodeTexImage")
        image.image = picture
        shader.inputs["Base Color"].default_value = (0, 0, 0, 1)
        shader.inputs["Emission Strength"].default_value = 1.0
        nodes.links.new(image.outputs["Color"], shader.inputs["Emission Color"])
        if name.endswith("png"):
            nodes.links.new(image.outputs["Alpha"], shader.inputs["Alpha"])
        wide = high * picture.size[0] / picture.size[1]
        bpy.ops.mesh.primitive_plane_add(size=1)
        made = bpy.context.object
        made.data.materials.append(far)
        made.matrix_world = (Matrix.Translation((x, y, 0)) @ Matrix.Rotation(math.pi / 2, 4, "Y")
                             @ Matrix.Diagonal((wide, high, 1, 1)))


def camcorder():
    """All of it. Returns the corners of the screen: along its top, then back along its foot."""
    silver = material("silver", (0.56, 0.565, 0.57), 0.72, 0.30, grain=0.03)
    dark = material("dark", (0.020, 0.021, 0.024), 0, 0.42, grain=0.06)
    rubber = material("rubber", (0.010, 0.010, 0.011), 0, 0.7)
    chrome = material("chrome", (0.75, 0.76, 0.78), 1, 0.14)
    glass = material("glass", (0.004, 0.006, 0.012), 0, 0.04, 1)
    white = material("white", (0.7, 0.7, 0.68), 0, 0.5)
    red = material("red", (0.42, 0.02, 0.01), 0, 0.42)
    lamp = material("lamp", (0.85, 0.13, 0.0), 0, 0.4)
    shader = lamp.node_tree.nodes["Principled BSDF"]
    shader.inputs["Emission Color"].default_value = (1, 0.13, 0.0, 1)
    shader.inputs["Emission Strength"].default_value = 0.7
    body((silver, dark, rubber, chrome, glass, white, lamp, red))
    before = set(bpy.data.objects)
    lid(dark, rubber, chrome, white, glass)
    bpy.context.view_layer.update()
    # Square to the side it folds out of, facing whoever holds the camcorder.
    place = Matrix.Translation((-2.5, 0.42, 8.45)) @ Matrix.Rotation(math.pi / 2, 4, "Y")
    for made in set(bpy.data.objects) - before:
        made.matrix_world = place @ made.matrix_world
    # The hinge between the two.
    box((-2.95, -2.1, 1.9), (-2.5, 0.2, 2.95), 0.1, dark)
    for y in (-2.45, 0.2):
        box((-3.0, y, 2.2), (-2.42, y + 0.36, 2.92), 0.12, rubber)
    wide, high = SCREEN[0] / 100, SCREEN[1] / 100
    return [place @ Vector(at) for at in ((0, 0, -0.1), (wide, 0, -0.1), (wide, -high, -0.1), (0, -high, -0.1))]


def ease(share):
    share = min(max(share, 0.0), 1.0)
    return share * share * (3 - 2 * share)


def view_at(share, away, upright, corners):
    """The view that far along: beside it and a little above, then square on to the screen."""
    turn = ease((share - 0.08) / 0.80)
    push = ease((share - 0.22) / 0.78)
    middle = sum(corners, Vector()) / 4
    spot = Vector((-1.7, -0.2, 4.6)).lerp(middle, ease((share - 0.05) / 0.75))
    # Near enough that nothing but the screen is left in the window.
    short = 4.86 if not upright else SCREEN[0] / 100 * 0.972
    near = short / 2 / math.tan(FIELD / 2)
    far = away * (1 - 0.05 * share)
    distance = math.exp(math.log(far) * (1 - push) + math.log(near) * push)
    around, up = math.radians(37 * (1 - turn)), math.radians(21 * (1 - turn))
    way = Vector((math.cos(up) * math.cos(around), math.sin(up), math.cos(up) * math.sin(around)))
    back = way.normalized()
    over = Vector((0, 0, 1)) if upright else Vector((0, 1, 0))
    right = over.cross(back).normalized()
    over = back.cross(right)
    made = Matrix((right, over, back)).transposed().to_4x4()
    roll = Matrix.Rotation(math.radians(7 * (1 - turn)), 4, "Z")
    return Matrix.Translation(spot + back * distance) @ made @ roll, (spot + back * distance - middle).length


def use_graphics_card(scene):
    settings = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "METAL"):
        try:
            settings.compute_device_type = kind
        except TypeError:
            continue
        settings.get_devices()
        if any(device.type == kind for device in settings.devices):
            for device in settings.devices:
                device.use = device.type == kind
            scene.cycles.device = "GPU"
            return


def stage(upright):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    corners = camcorder()
    before = set(bpy.data.objects)
    bench()
    far_off()
    bpy.context.view_layer.update()
    # Lying on its other side, so that the screen stands up: the world turns instead of it.
    lie = Matrix.Translation((0, 0, 0.72)) @ Matrix.Rotation(math.pi / 2, 4, "X") if upright else Matrix()
    for made in set(bpy.data.objects) - before:
        made.matrix_world = lie @ made.matrix_world
    return shoot(((6, 16, 16), (0, 0, 3), 9, 4200), ((16, 7, -6), (0, 0, 2), 10, 1300)), corners


def shoot(*lamps):
    """Lights what is there, and sets the camera up."""
    scene = bpy.context.scene
    for at, spot, across, power in lamps:
        lamp = bpy.data.lights.new("lamp", "AREA")
        lamp.size, lamp.energy = across, power
        made = bpy.data.objects.new("lamp", lamp)
        scene.collection.objects.link(made)
        facing = (Vector(spot) - Vector(at)).to_track_quat("-Z", "Y").to_matrix().to_4x4()
        made.matrix_world = Matrix.Translation(at) @ facing
    world = bpy.data.worlds.new("world")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.68, 0.82, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.6
    scene.world = world
    view = bpy.data.cameras.new("view")
    view.sensor_fit = "AUTO"
    view.angle = FIELD
    view.clip_end = 500
    view.dof.use_dof = True
    view.dof.aperture_fstop = 0.11
    scene.camera = bpy.data.objects.new("view", view)
    scene.collection.objects.link(scene.camera)
    scene.render.engine = "CYCLES"
    use_graphics_card(scene)
    scene.cycles.samples = 48 if QUICK else 160
    scene.cycles.use_denoising = True
    scene.render.use_persistent_data = True
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.image_settings.file_format = "WEBP"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.image_settings.quality = 74
    return scene


def film(name, size, scene, corners, view, folder, **more):
    """Takes every picture, and packs them. `view` says where the camera is, and how far off it is sharp."""
    scene.render.resolution_x, scene.render.resolution_y = size
    places, pictures = [], []
    for frame in ([*range(0, FRAMES, 12), FRAMES - 1] if QUICK else range(FRAMES)):
        share = frame / (FRAMES - 1)
        at, focus = view(share)
        scene.camera.matrix_world = at
        scene.camera.data.dof.focus_distance = focus
        bpy.context.view_layer.update()
        seen = [world_to_camera_view(scene, scene.camera, corner) for corner in corners]
        places.append([round(value, 5) for spot in seen for value in (spot.x, 1 - spot.y)])
        picture = Path(folder) / f"{name}-{frame:02}.webp"
        scene.render.filepath = str(picture)
        bpy.ops.render.render(write_still=True)
        pictures.append(picture.read_bytes())
    if not QUICK:
        header = json.dumps({**more, "size": size, "corners": places, "lengths": [len(picture) for picture in pictures]},
                            separators=(",", ":")).encode()
        (OUT / f"{name}.bin").write_bytes(len(header).to_bytes(4, "little") + header + b"".join(pictures))


def render(name, size, away, upright, folder):
    scene, corners = stage(upright)
    if upright:
        # From the top left as it is seen then.
        corners = [corners[3], corners[0], corners[1], corners[2]]
    film(name, size, scene, corners, lambda share: view_at(share, away, upright, corners), folder)


def render_all(kinds, render):
    with tempfile.TemporaryDirectory() as scratch:
        for kind in kinds:
            render(*kind, sys.argv[-1] if QUICK else scratch)


if __name__ == "__main__":
    render_all(KINDS, render)
