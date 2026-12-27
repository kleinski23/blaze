"""Art for the opening screens: the carved wordmark.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-title.py

Writes assets/farm/ui/opening/wordmark.webp. The view behind them, vista*.webp, is a
picture of the farm itself at dusk, taken from the running game."""
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/farm/ui/opening"


def fresh(width, height):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 160
    scene.cycles.use_denoising = True
    scene.render.film_transparent = True
    scene.render.resolution_x, scene.render.resolution_y = width, height
    scene.render.image_settings.file_format = "WEBP"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.quality = 88
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    world = bpy.data.worlds.new("dusk")
    world.use_nodes = True
    sky = world.node_tree.nodes["Background"].inputs
    sky[0].default_value, sky[1].default_value = (0.30, 0.33, 0.42, 1), 0.55
    scene.world = world
    return scene


def lamp(scene, at, aim, size, energy, color):
    light = bpy.data.lights.new("lamp", "AREA")
    light.size, light.energy, light.color = size, energy, color
    body = bpy.data.objects.new("lamp", light)
    body.location = at
    body.rotation_euler = (Vector(aim) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(body)


def eye(scene, at, aim, lens=None, wide=None):
    data = bpy.data.cameras.new("eye")
    if wide:
        data.type, data.ortho_scale = "ORTHO", wide
    else:
        data.lens = lens
    camera = bpy.data.objects.new("eye", data)
    camera.location = at
    camera.rotation_euler = (Vector(aim) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(camera)
    scene.camera = camera


def write(scene, name):
    scene.render.filepath = str(OUT / f"{name}.webp")
    bpy.ops.render.render(write_still=True)


def paint(name, color, rough, grain=None):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    nodes, links = made.node_tree.nodes, made.node_tree.links
    skin = nodes["Principled BSDF"]
    skin.inputs["Base Color"].default_value = (*color, 1)
    skin.inputs["Roughness"].default_value = rough
    if grain:
        place = nodes.new("ShaderNodeTexCoord")
        stretch = nodes.new("ShaderNodeMapping")
        stretch.inputs["Scale"].default_value = (0.7, 7, 7)
        noise = nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 2.2
        noise.inputs["Detail"].default_value = 9
        noise.inputs["Distortion"].default_value = 0.7
        ramp = nodes.new("ShaderNodeValToRGB")
        ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[1].position = 0.35, 0.68
        ramp.color_ramp.elements[0].color = (*grain, 1)
        ramp.color_ramp.elements[1].color = (*color, 1)
        bump = nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = 0.35
        links.new(place.outputs["Object"], stretch.inputs["Vector"])
        links.new(stretch.outputs["Vector"], noise.inputs["Vector"])
        links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
        links.new(ramp.outputs["Color"], skin.inputs["Base Color"])
        links.new(noise.outputs["Fac"], bump.inputs["Height"])
        links.new(bump.outputs["Normal"], skin.inputs["Normal"])
    return made


def wordmark():
    scene = fresh(1500, 760)
    font = bpy.data.fonts.load("C:/Windows/Fonts/palab.ttf")
    face = paint("face", (0.93, 0.72, 0.36), 0.42, (0.80, 0.50, 0.19))
    walnut = paint("walnut", (0.115, 0.046, 0.022), 0.5, (0.05, 0.019, 0.010))

    def word(text, x, y, size):
        for swell, depth, z, skin in ((0.062, 0.13, 0.0, walnut), (0.0, 0.10, 0.17, face)):
            curve = bpy.data.curves.new(text, "FONT")
            curve.body, curve.font, curve.size = text, font, size
            curve.align_x, curve.align_y = "CENTER", "CENTER"
            curve.space_character = 1.07
            curve.offset, curve.extrude = swell, depth
            curve.bevel_depth, curve.bevel_resolution = 0.028, 4
            curve.materials.append(skin)
            body = bpy.data.objects.new(text, curve)
            body.location = (x, y, z)
            scene.collection.objects.link(body)

    word("Blaze", -0.62, 0.62, 2.15)
    word("Valley", 0.62, -0.88, 2.15)
    lamp(scene, (-4, 5, 6), (0, 0, 0), 2.5, 900, (1, 0.86, 0.68))
    lamp(scene, (4.5, -4, 4), (0, 0, 0), 3.5, 260, (1, 0.55, 0.28))
    eye(scene, (0, -2.2, 12), (0, -0.05, 0), wide=7.9)
    write(scene, "wordmark")


OUT.mkdir(parents=True, exist_ok=True)
wordmark()
