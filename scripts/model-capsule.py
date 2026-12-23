"""The Ember Market's capsule machine: the model, its baked paint and its two clips.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-capsule.py -- [--no-pictures | --only-pictures]

Writes assets/farm/store/machine.glb, and the pictures of the machine, the capsules and the
coins beside it. Built with the village kit,
so it stands beside the water tower and the lighthouse. Positions are written as the game sees
them: x right, y up, z toward the front.

assets/farm/ui/capsule-machine.js draws it and looks the parts up by name:
Machine, Body, Knob, Flap, Roof, LanternL, LanternR, Flame, Bulb_0.., Drop, DropTop,
DropBottom, Glass. The clips are `pull` (coin in, handle round, capsule out) and `open`.
"""
import math
import runpy
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

here = Path(__file__).resolve().parent
shops = runpy.run_path(str(here / "model-shops.py"), run_name="shops")
Shop, P, material, glow, round_roof = (shops[n] for n in ("Shop", "P", "material", "glow", "round_roof"))
STORE = here.parent / "assets/farm/store"
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
RARITY = {"common": "B9A57C", "rare": "2F86A6", "epic": "8A55B0", "legendary": "E79A2B"}
FPS = 30
GLOBE, GLOBE_R, CAPSULE_R = (0, 1.98, 0), 0.74, 0.135
KNOB, HINGE = (0, 0.93, 0.635), (0, 0.585, 0.655)
FAR = (0, 0, 40)


def made(name, build, origin=(0, 0, 0), seed=4):
    """One object from one kit, turning about `origin`."""
    kit = Shop(seed)
    build(kit)
    kit.c.build(name)
    obj = bpy.data.objects[name]
    work = bmesh.new()
    work.from_mesh(obj.data)
    bmesh.ops.remove_doubles(work, verts=work.verts, dist=0.0004)
    work.to_mesh(obj.data)
    work.free()
    obj.data.transform(Matrix.Translation(-P(*origin)))
    obj.location = P(*origin)
    return obj


# ---- The parts ----

def body(k):
    # A mossy round of ground, so it stands somewhere.
    k.lathe((0, -0.16, 0), [(0, 1.2), (0.08, 1.5), (0.16, 1.44)], k.leaf[0], 28)
    for i in range(24):
        a = math.tau * i / 24
        k.blob((math.cos(a) * 1.44, -0.03, math.sin(a) * 1.44), (0.19, 0.1, 0.17), k.stone, 2, 0.16)
    for x, z, r in ((0, 1.2, 0.2), (-0.42, 1.12, 0.15), (0.4, 1.15, 0.16), (0.1, 0.92, 0.12)):
        k.lathe((x, -0.01, z), [(0, r), (0.03, r * 0.93)], k.stone, 9)
    # Stone foot, painted cabinet, timber frame.
    k.block((0, 0.1, 0), (1.72, 0.2, 1.4), k.stone, 0.05)
    k.block((0, 0.71, 0), (1.4, 1.06, 1.1), k.teal[0], 0.02)
    for x in (-0.7, 0.7):
        for z in (-0.55, 0.55):
            k.block((x, 0.71, z), (0.15, 1.08, 0.15), k.timber, 0.04)
    for y, high in ((0.25, 0.11), (1.22, 0.12)):
        for z in (-0.57, 0.57):
            k.block((0, y, z), (1.54, high, 0.13), k.timber, 0.035)
        for x in (-0.72, 0.72):
            k.block((x, y, 0), (0.13, high, 1.2), k.timber, 0.035)
    for x in (-0.42, 0.42):
        k.block((x, 0.73, 0.562), (0.36, 0.76, 0.03), k.teal[2], 0.02)
        k.block((x, 0.73, 0.572), (0.28, 0.68, 0.03), k.teal[1], 0.02)
    # Where the handle goes.
    k.rod((0, 0.93, 0.55), (0, 0.93, 0.6), 0.265, k.brass, 24)
    k.rod((0, 0.93, 0.6), (0, 0.93, 0.625), 0.23, k.timber[1], 24)
    for i in range(8):
        a = math.tau * (i + 0.5) / 8
        k.blob((math.cos(a) * 0.247, 0.93 + math.sin(a) * 0.247, 0.605), (0.014,) * 3, k.iron, 1, 0)
    # Coin slot on the right, hemp leaf on the left.
    k.block((0.45, 0.95, 0.6), (0.19, 0.26, 0.04), k.brass, 0.02)
    k.block((0.45, 0.96, 0.622), (0.03, 0.14, 0.01), k.ink, 0.002)
    k.rod((-0.45, 0.93, 0.585), (-0.45, 0.93, 0.605), 0.15, k.brass, 20)
    k.rod((-0.45, 0.93, 0.6), (-0.45, 0.93, 0.615), 0.128, k.timber[2], 20)
    k.hemp((-0.45, 0.875, 0.622), 0.15)
    # The dark way out, in a timber arch, and the tray.
    k.block((0, 0.44, 0.585), (0.42, 0.34, 0.02), k.ink, 0.002)
    for x in (-0.255, 0.255):
        k.block((x, 0.42, 0.62), (0.09, 0.42, 0.12), k.timber, 0.025)
    k.block((0, 0.645, 0.62), (0.64, 0.09, 0.14), k.timber, 0.03)
    k.block((0, 0.21, 0.86), (0.66, 0.05, 0.56), k.plank, 0.015)
    k.block((0, 0.25, 1.13), (0.74, 0.12, 0.07), k.timber, 0.025)
    for x in (-0.345, 0.345):
        k.block((x, 0.25, 0.86), (0.06, 0.12, 0.52), k.timber, 0.02)
    # The collar that carries the globe, and four brass ribs up to the roof.
    k.lathe((0, 1.27, 0), [(0, 0.7), (0.07, 0.72), (0.1, 0.66)], k.cream, 28)
    k.lathe((0, 1.35, 0), [(0, 0.66), (0.08, 0.62), (0.15, 0.54)], k.brass, 28)
    for i in range(4):
        a = math.tau * (i + 0.5) / 4
        arc = [GLOBE_R + 0.022] * 11
        k.path([(math.cos(a) * r * math.cos(t), GLOBE[1] + r * math.sin(t), math.sin(a) * r * math.cos(t))
                for r, t in zip(arc, (math.radians(-46 + 9.6 * j) for j in range(11)))], [0.021] * 11, k.brass, 6)
    # Lantern arms, and what grows about its feet.
    for side in (-1, 1):
        k.path([(side * 0.72, 1.2, 0.4), (side * 0.9, 1.3, 0.45), (side * 1.02, 1.24, 0.48)], [0.03, 0.026, 0.02],
               k.iron, 6)
    k.creeper([(-0.78, 0.12, 0.62), (-0.72, 0.5, 0.66), (-0.78, 0.85, 0.64), (-0.7, 1.24, 0.65)],
              (0, 0, 1), 0.07, 1, 70)
    k.creeper([(0.78, 0.12, -0.2), (0.79, 0.6, -0.1), (0.79, 1.0, -0.25)], (1, 0, 0), 0.08, 0, 50)
    k.pot(0.98, 0.72, 1.15)
    k.pot(1.18, 0.38, 0.85)
    k.plant(-1.08, 0.3, 0.58)
    k.verge((-1.2, 0.85), (-0.5, 1.2), 5)
    k.verge((0.55, 1.2), (1.2, 0.95), 4)
    k.verge((-1.1, -0.8), (1.1, -0.8), 7)


def knob(k):
    x, y, z = KNOB
    k.rod((x, y, z - 0.02), (x, y, z + 0.035), 0.175, k.cream, 20)
    k.rod((x, y, z + 0.03), (x, y, z + 0.05), 0.125, k.red[0], 20)
    k.block((x, y, z + 0.085), (0.4, 0.085, 0.07), k.brass, 0.03)
    for side in (-1, 1):
        k.blob((x + side * 0.2, y, z + 0.09), (0.062,) * 3, k.red[2], 2, 0)
    k.blob((x, y, z + 0.12), (0.05, 0.05, 0.03), k.brass, 2, 0)


def flap(k):
    k.block((0, 0.44, 0.668), (0.39, 0.3, 0.025), k.copper, 0.01)
    k.rod((-0.2, HINGE[1], 0.665), (0.2, HINGE[1], 0.665), 0.018, k.brass, 8)
    k.hemp((0, 0.385, 0.685), 0.15, [k.brass], fingers=5)


def roof(k):
    k.lathe((0, 2.5, 0), [(-0.06, 0.86), (0.02, 0.88), (0.05, 0.8)], k.cream, 32)
    round_roof(k, 0, 2.55, 0, 0.84, 0.62, k.red)
    # A little lantern on top keeps the ember.
    k.lathe((0, 3.14, 0), [(0, 0.15), (0.05, 0.13)], k.brass, 10)
    for i in range(5):
        a = math.tau * i / 5
        k.rod((math.cos(a) * 0.105, 3.18, math.sin(a) * 0.105), (math.cos(a) * 0.105, 3.42, math.sin(a) * 0.105),
              0.013, k.iron, 5)
    k.lathe((0, 3.4, 0), [(0, 0.16), (0.04, 0.15), (0.17, 0.025)], k.red, 10)
    k.blob((0, 3.6, 0), (0.035,) * 3, k.brass, 1, 0)


def flame(k):
    hot = glow("Ember core", "FFD27A", 1.4)
    k.lathe((0, 3.19, 0), [(0, 0.03), (0.05, 0.065), (0.12, 0.04), (0.19, 0.006)], hot, 9)


def lantern(side):
    def build(k):
        x, y, z = side * 1.02, 1.24, 0.48
        k.rod((x, y, z), (x, y - 0.09, z), 0.01, k.iron, 5)
        k.lathe((x, y - 0.17, z), [(0, 0.1), (0.03, 0.09), (0.085, 0.02)], k.iron, 8)
        k.lathe((x, y - 0.33, z), [(0, 0.062), (0.08, 0.075), (0.16, 0.062)], k.honey, 8)
        k.lathe((x, y - 0.36, z), [(0, 0.05), (0.03, 0.085)], k.iron, 8)
    return build


def half(name, top):
    """Half a capsule. The top is left pale: the game paints it in its rarity's colour."""
    work = bmesh.new()
    bmesh.ops.create_uvsphere(work, u_segments=24, v_segments=14, radius=CAPSULE_R)
    bmesh.ops.bisect_plane(work, geom=[*work.verts, *work.edges, *work.faces], plane_co=(0, 0, 0),
                           plane_no=(0, 0, 1 if top else -1), clear_inner=True)
    rim = [e for e in work.edges if e.is_boundary]
    # A lip where the halves meet, turned in so an open half has a thickness.
    lip = bmesh.ops.extrude_edge_only(work, edges=rim)["geom"]
    for v in (g for g in lip if isinstance(g, bmesh.types.BMVert)):
        v.co = Vector((v.co.x * 1.07, v.co.y * 1.07, 0.012 if top else -0.012))
    edge = [g for g in lip if isinstance(g, bmesh.types.BMEdge)]
    inner = bmesh.ops.extrude_edge_only(work, edges=edge)["geom"]
    for v in (g for g in inner if isinstance(g, bmesh.types.BMVert)):
        v.co = Vector((v.co.x * 0.8, v.co.y * 0.8, 0))
    bmesh.ops.recalc_face_normals(work, faces=work.faces)
    mesh = bpy.data.meshes.new(name)
    work.to_mesh(mesh)
    work.free()
    for face in mesh.polygons:
        face.use_smooth = True
    mesh.materials.append(material("Capsule " + name, "FFFFFF" if top else "F6EAD0", 0.5))
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    return obj


def glass():
    bpy.ops.mesh.primitive_uv_sphere_add(segments=40, ring_count=24, radius=GLOBE_R, location=P(*GLOBE))
    obj = bpy.context.object
    obj.name = obj.data.name = "Glass"
    for face in obj.data.polygons:
        face.use_smooth = True
    mat = material("Glass", "DDF0E6", 0.06)
    mat.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.14
    mat.surface_render_method = "BLENDED"
    obj.data.materials.append(mat)
    return obj


# ---- Baked paint ----

def bake(objects, size, samples):
    """Paint, wood grain and the shade in the corners, in one picture for every part."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    picture = bpy.data.images.new("machine-paint", size, size)
    for mat in {slot.material for obj in objects for slot in obj.material_slots}:
        nodes, links = mat.node_tree.nodes, mat.node_tree.links
        shader = nodes["Principled BSDF"]
        lit = shader.inputs["Emission Strength"].default_value > 0
        out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
        light = nodes.new("ShaderNodeEmission")
        base = shader.inputs["Base Color"]
        color = nodes.new("ShaderNodeRGB")
        color.outputs[0].default_value = base.default_value
        paint = base.links[0].from_socket if base.links else color.outputs[0]
        if not lit:
            shade = nodes.new("ShaderNodeAmbientOcclusion")
            shade.samples = 12
            shade.inputs["Distance"].default_value = 0.42
            # Corners go warm and dark, never black.
            deep = nodes.new("ShaderNodeMix")
            deep.data_type = "RGBA"
            deep.inputs["A"].default_value = (0.17, 0.09, 0.10, 1)
            deep.inputs["B"].default_value = (1, 1, 1, 1)
            links.new(shade.outputs["AO"], deep.inputs["Factor"])
            place = nodes.new("ShaderNodeNewGeometry")
            grain = nodes.new("ShaderNodeTexNoise")
            grain.inputs["Scale"].default_value = 7
            grain.inputs["Detail"].default_value = 5
            links.new(place.outputs["Position"], grain.inputs["Vector"])
            spread = nodes.new("ShaderNodeMapRange")
            spread.inputs["From Min"].default_value, spread.inputs["From Max"].default_value = 0.3, 0.7
            spread.inputs["To Min"].default_value, spread.inputs["To Max"].default_value = 0.8, 1.14
            links.new(grain.outputs["Fac"], spread.inputs["Value"])
            for other in (deep.outputs["Result"], spread.outputs["Result"]):
                blend = nodes.new("ShaderNodeMix")
                blend.data_type, blend.blend_type = "RGBA", "MULTIPLY"
                blend.inputs["Factor"].default_value = 1
                links.new(paint, blend.inputs["A"])
                links.new(other, blend.inputs["B"])
                paint = blend.outputs["Result"]
        links.new(paint, light.inputs["Color"])
        links.new(light.outputs["Emission"], out.inputs["Surface"])
        target = nodes.new("ShaderNodeTexImage")
        target.image = picture
        nodes.active = target
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.0015, area_weight=0.2)
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.bake(type="EMIT", margin=4)
    picture.pack()
    mat = bpy.data.materials.new("Paint")
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    sheet = nodes.new("ShaderNodeTexImage")
    sheet.image = picture
    mat.node_tree.links.new(sheet.outputs["Color"], nodes["Principled BSDF"].inputs["Base Color"])
    nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.8
    for obj in objects:
        obj.data.materials.clear()
        obj.data.materials.append(mat)
        for layer in list(obj.data.color_attributes):
            obj.data.color_attributes.remove(layer)


# ---- Clips ----

def turn(x=0, y=0, z=0):
    """Degrees about the game's axes, as Blender's."""
    return Matrix.Rotation(math.radians(x), 4, "X") @ Matrix.Rotation(math.radians(-z), 4, "Y") @ \
        Matrix.Rotation(math.radians(y), 4, "Z")


def clip(name, moves):
    """`moves`: object to a list of (frame, {at, turn, size}); what is left out stays put."""
    for obj, keys in moves.items():
        obj.rotation_mode = "XYZ"
        data = obj.animation_data_create()
        data.action = bpy.data.actions.new(f"{name}.{obj.name}")
        for frame, key in keys:
            obj.location = P(*key.get("at", (0, 0, 0))) if "at" in key else obj["home"]
            angles = key.get("turn", (0, 0, 0))
            # Whole turns must not be folded away, so the angles are set as they are.
            obj.rotation_euler = (math.radians(angles[0]), math.radians(-angles[2]), math.radians(angles[1]))
            w, h, d = key.get("size", (1, 1, 1))
            obj.scale = (w, d, h)
            for path in ("location", "rotation_euler", "scale"):
                obj.keyframe_insert(path, frame=frame)
        track = data.nla_tracks.new()
        track.name = name
        track.strips.new(name, 0, data.action)
        data.action = None
        obj.location, obj.rotation_euler, obj.scale = obj["home"], (0, 0, 0), (1, 1, 1)


def animate(part):
    machine, drop = part["Machine"], part["Drop"]

    def swing(first, sizes, step=7):
        keys = [(0, {}), (first, {})]
        for i, size in enumerate(sizes):
            keys.append((first + step * (i + 1), {"turn": (size * 0.4, 0, size)}))
        return keys + [(first + step * (len(sizes) + 1), {})]

    def hop(*steps):
        return [(frame, {"at": (0, high, 0)}) for frame, high in steps]

    lift = CAPSULE_R + 0.235
    clip("pull", {
        part["Knob"]: [(0, {}), (6, {"turn": (0, 0, 24)}), (15, {"turn": (0, 0, -190)}), (19, {"turn": (0, 0, -170)}),
                       (30, {"turn": (0, 0, -378)}), (36, {"turn": (0, 0, -360)})],
        machine: [(0, {}), (6, {"size": (1.035, 0.94, 1.035)}), (12, {"size": (0.975, 1.045, 0.975), "turn": (0, 0, 1.4)}),
                  (18, {"size": (1.02, 0.97, 1.02), "turn": (0, 0, -1.6)}), (24, {"size": (0.985, 1.03, 0.985), "turn": (0, 0, 1.2)}),
                  (31, {}), (38, {"size": (1.045, 0.92, 1.045)}), (43, {"size": (0.96, 1.07, 0.96)}),
                  (50, {"size": (1.015, 0.985, 1.015)}), (57, {})],
        part["Roof"]: hop((0, 0), (8, 0), (13, 0.05), (18, 0), (24, 0.03), (29, 0), (39, 0), (45, 0.11), (52, 0),
                          (56, 0.02), (60, 0)),
        part["LanternL"]: swing(5, (16, -14, 12, 15, -13, 9, -6, 3)),
        part["LanternR"]: swing(7, (-15, 15, -11, -15, 12, -9, 6, -3)),
        part["Flap"]: [(0, {}), (39, {}), (43, {"turn": (-88, 0, 0)}), (51, {"turn": (-80, 0, 0)}), (57, {"turn": (12, 0, 0)}),
                       (62, {"turn": (-9, 0, 0)}), (67, {})],
        drop: [(0, {"at": (0, 0.42, 0.42), "size": (0.01,) * 3}), (38, {"at": (0, 0.42, 0.42), "size": (0.01,) * 3}),
               (40, {"at": (0, 0.43, 0.5), "size": (0.8,) * 3, "turn": (-80, 0, 0)}), (45, {"at": (0, 0.47, 0.72), "turn": (20, 10, 0)}),
               (50, {"at": (0.02, lift, 0.88), "size": (1.12, 0.84, 1.12), "turn": (160, 20, 0)}),
               (56, {"at": (0.03, lift + 0.15, 0.93), "size": (0.96, 1.05, 0.96), "turn": (270, 24, 0)}),
               (62, {"at": (0.03, lift, 0.95), "size": (1.06, 0.92, 1.06), "turn": (338, 20, 0)}),
               (66, {"at": (0.03, lift + 0.035, 0.95), "turn": (350, 15, 6)}), (71, {"at": (0.03, lift, 0.95), "turn": (360, 12, 0)})],
    })
    front = (0, 1.62, 2.7)
    shake = [(16 + 3 * i, {"at": front, "turn": (360, 12, side * (5 + i * 2.6)), "size": (1 + i * 0.022,) * 3})
             for i, side in enumerate((1, -1, 1, -1, 1, -1, 1))]
    clip("open", {
        drop: [(0, {"at": (0.03, lift, 0.95), "turn": (360, 12, 0)}), (4, {"at": (0.03, lift - 0.02, 0.95), "size": (1.12, 0.82, 1.12), "turn": (360, 12, 0)}),
               (13, {"at": front, "turn": (360, 12, 0)}), *shake,
               (37, {"at": front, "turn": (360, 12, 0), "size": (1.28, 0.82, 1.28)}), (40, {"at": front, "turn": (360, 12, 0), "size": (1.1,) * 3}),
               (56, {"at": front, "turn": (360, 12, 0)})],
        part["DropTop"]: [(0, {}), (37, {}), (56, {"at": (0.5, 1.35, 0.1), "turn": (-50, 0, -150)})],
        part["DropBottom"]: [(0, {}), (37, {}), (56, {"at": (-0.32, -1.25, 0.1), "turn": (30, 0, 90)})],
    })


# ---- Pictures ----

def look(size, at, eye, tall):
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE_NEXT"
    scene.render.resolution_x, scene.render.resolution_y = size
    scene.render.film_transparent = True
    scene.view_settings.view_transform = "Standard"
    if scene.world is None:
        scene.world = bpy.data.worlds.new("day")
        scene.world.use_nodes = True
        scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.62, 0.7, 0.72, 1)
        scene.world.node_tree.nodes["Background"].inputs[1].default_value = 0.65
        sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
        sun.data.energy, sun.data.angle, sun.data.color = 2.6, 0.2, (1, 0.9, 0.74)
        sun.rotation_euler = (math.radians(46), math.radians(-14), math.radians(-32))
        scene.collection.objects.link(sun)
        scene.camera = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
        scene.collection.objects.link(scene.camera)
        scene.camera.data.type = "ORTHO"
    camera = scene.camera
    camera.location = P(*eye)
    camera.rotation_euler = (P(*at) - camera.location).to_track_quat("-Z", "Y").to_euler()
    camera.data.ortho_scale = tall


def shoot(path, form="PNG"):
    settings = bpy.context.scene.render.image_settings
    settings.file_format, settings.color_mode, settings.quality = form, "RGBA", 88
    bpy.context.scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def coin(k, x, y, z, lean=0.0, spin=0.0):
    """An Ember: a chunky brass coin with a flame on it, lying down unless it leans back."""
    turn = Matrix.Rotation(lean, 3, "X") @ Matrix.Rotation(spin, 3, "Y")

    def ring(radius, high):
        return [P(*(Vector((x, y, z)) + turn @ Vector((math.cos(a) * radius, high, math.sin(a) * radius))))
                for a in (math.tau * i / 14 for i in range(14))]

    rust, hot = material("Ember rust", "B4502C"), glow("Ember flame", "FFC45E", 0.55)
    loops = [ring(0.47, 0), ring(0.5, 0.03), ring(0.5, 0.1), ring(0.46, 0.13), ring(0.38, 0.13), ring(0.36, 0.1)]
    for step, (low, high) in enumerate(zip(loops, loops[1:])):
        for i in range(14):
            j = (i + 1) % 14
            k.c.face([low[i], high[i], high[j], low[j]], k.brass if step != 1 or i % 2 else k.copper)
    k.c.face(loops[-1][::-1], rust)
    shape = [(0, -.27), (.13, -.22), (.19, -.1), (.17, .03), (.1, .12), (.06, .29), (-.03, .14), (-.08, .19), (-.16, .05),
             (-.2, -.08), (-.14, -.22)]
    for size, high, mat in ((1, 0.125, hot), (0.5, 0.14, k.cream)):
        k.c.face([P(*(Vector((x, y, z)) + turn @ Vector((u * size, high, -(v * size - 0.06 * (1 - size) * 2)))))
                  for u, v in shape], mat)


def ember(k):
    coin(k, 0, 0, 0, math.radians(68), math.radians(-6))


def spool(k):
    wool = [material("Wool " + c, c) for c in ("3E8A86", "347673", "4C9C96")]
    k.lathe((0, 0, 0), [(0, 0.36), (0.1, 0.36), (0.13, 0.3)], k.plank, 14)
    for i in range(6):
        k.lathe((0, 0.12 + i * 0.09, 0), [(0, 0.26), (0.045, 0.3), (0.09, 0.26)], wool[i % 3], 14)
    k.lathe((0, 0.66, 0), [(0, 0.3), (0.03, 0.36), (0.13, 0.36)], k.plank, 14)
    k.lathe((0, 0.785, 0), [(0, 0.11), (0.01, 0.11)], k.ink, 10)


def pile(size):
    """More coins for a bigger pack: a coin or two, stacks, and at last a chest of them."""
    def build(k):
        def stack(x, z, high):
            for i in range(high):
                coin(k, x + k.rng.uniform(-.05, .05), i * 0.132, z + k.rng.uniform(-.05, .05), 0, k.rng.uniform(0, 1))
        if size == 0:
            stack(-0.12, 0, 2)
            coin(k, 0.3, 0.46, 0.35, math.radians(64), 0.1)
        elif size == 1:
            stack(-0.5, -0.1, 5)
            stack(0.5, 0, 3)
            coin(k, 0.05, 0.46, 0.62, math.radians(66), -0.1)
        elif size == 2:
            stack(-0.95, 0, 4)
            stack(0, -0.35, 8)
            stack(0.95, -0.05, 6)
            coin(k, -0.4, 0.46, 0.7, math.radians(66), 0.15)
            coin(k, 0.6, 0.46, 0.75, math.radians(60), -0.2)
        else:
            k.block((0, 0.5, 0), (2.5, 1.0, 1.4), k.plank, 0.03)
            for x in (-1.2, -0.45, 0.45, 1.2):
                k.block((x, 0.5, 0), (0.13, 1.06, 1.48), k.brass if abs(x) < 1 else k.timber, 0.03)
            for y in (0.06, 0.98):
                k.block((0, y, 0), (2.62, 0.13, 1.5), k.timber, 0.03)
            k.block((0, 0.72, 0.74), (0.34, 0.4, 0.08), k.brass, 0.03)
            k.block((0, 0.7, 0.785), (0.06, 0.16, 0.02), k.ink, 0.004)
            k.block((0, 1.72, -0.86), (2.62, 1.3, 0.16), k.plank, 0.03, pitch=-0.24)
            for x in (-1.2, 1.2):
                k.block((x, 1.72, -0.84), (0.15, 1.34, 0.22), k.timber, 0.03, pitch=-0.24)
            for i in range(34):
                a, r = i * 2.4, math.sqrt(i / 34)
                coin(k, math.cos(a) * r * 0.92, 1.0 + (1 - r) * 0.42 + k.rng.uniform(0, .05), math.sin(a) * r * 0.36,
                     k.rng.uniform(-.1, .6), k.rng.uniform(-.6, .6))
            stack(1.5, 0.85, 2)
            coin(k, -1.0, 0.46, 1.1, math.radians(64), 0.15)
    return build


def pictures(part):
    """Everything the store shows as a picture. Uses the plain paint, so it comes before the bake."""
    bulbs = [made(f"Shown bulb {i}", lambda k: k.blob((0, 0, 0), (0.042,) * 3, glow("Bulb", "FFE2A0", 1), 2, 0)) for i in range(16)]
    for i, obj in enumerate(bulbs):
        obj.location = P(math.sin(math.tau * i / 16) * 0.885, 2.47, math.cos(math.tau * i / 16) * 0.885)
    halves = (part["DropTop"], part["DropBottom"])
    paint = {name: material("Shown " + name, code, 0.35) for name, code in RARITY.items()}
    shown = []
    # The same packing as in capsule-machine.js.
    for layer in range(3):
        for row in range(-3, 4):
            for column in range(-3, 4):
                at = Vector(((column + row % 2 / 2 + layer % 2 / 2) * 0.274, 1.635 + layer * 0.225, (row + layer % 2 / 3) * 0.238))
                if (at - Vector(GLOBE)).length > 0.585 or (layer == 2 and (row + column * 2) % 3 == 0):
                    continue
                turn = Matrix.Rotation(len(shown) * 1.7, 4, "X") @ Matrix.Rotation(len(shown) * 2.3, 4, "Y")
                for obj in halves:
                    copy = obj.copy()
                    copy.data = obj.data.copy()
                    bpy.context.collection.objects.link(copy)
                    copy.matrix_world = Matrix.Translation(P(*at)) @ turn
                    if obj is halves[0]:
                        copy.data.materials[0] = paint[("common", "rare", "common", "epic", "common", "rare", "legendary")[len(shown) // 2 % 7]]
                    shown.append(copy)
    for obj in halves:
        obj.hide_render = True
    look((720, 960), (0, 1.74, 0), (1.3, 3.0, 9), 4.05)
    shoot(STORE / "machine.webp", "WEBP")
    for obj in [*bulbs, *shown]:
        bpy.data.objects.remove(obj, do_unlink=True)
    for obj in part.values():
        obj.hide_render = True

    for obj in halves:
        obj.hide_render = False
        obj.matrix_world = Matrix.Rotation(math.radians(-18), 4, "Y") @ Matrix.Rotation(math.radians(14), 4, "X")
    look((256, 256), (0, 0, 0), (0, 0.5, 3), CAPSULE_R * 2.5)
    pale = halves[0].data.materials[0]
    for name in RARITY:
        halves[0].data.materials[0] = paint[name]
        shoot(STORE / f"capsule-{name}.webp", "WEBP")
    halves[0].data.materials[0] = pale
    for obj in halves:
        obj.hide_render = True

    for name, build, at, tall, pixels in (("ember", ember, (0, 0.05, 0), 1.16, 128), ("thread", spool, (0, 0.4, 0), 1.1, 128),
                                          *((f"pack-{i}", pile(i), (0, (0.42, 0.42, 0.6, 1.0)[i], 0), (1.5, 2.1, 3.0, 4.0)[i], 360)
                                            for i in range(4))):
        obj = made("Shown " + name, build)
        look((pixels, pixels), at, (at[0] + 0.7, at[1] + 2.2, 6), tall)
        shoot(STORE / f"{name}.webp", "WEBP")
        bpy.data.objects.remove(obj, do_unlink=True)
    for obj in part.values():
        obj.hide_render = False


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = FPS
    part = {"Body": made("Body", body), "Knob": made("Knob", knob, KNOB), "Flap": made("Flap", flap, HINGE),
            "Roof": made("Roof", roof), "Flame": made("Flame", flame, (0, 3.19, 0)),
            "LanternL": made("LanternL", lantern(-1), (-1.02, 1.24, 0.48)),
            "LanternR": made("LanternR", lantern(1), (1.02, 1.24, 0.48)),
            "DropTop": half("DropTop", True), "DropBottom": half("DropBottom", False)}
    part["Glass"] = glass()
    if "--no-pictures" not in args:
        pictures(part)
    if "--only-pictures" in args:
        return
    bulb = made("Bulb_0", lambda k: k.blob((0, 0, 0), (0.042,) * 3, glow("Bulb", "FFE2A0", 1), 2, 0))
    for obj, x in ((part["DropTop"], 0), (part["DropBottom"], 2), (bulb, 4)):
        obj.matrix_world = Matrix.Translation(P(x, *FAR[1:]))
    bake([obj for name, obj in part.items() if name != "Glass"] + [bulb], 1024, 24)
    for obj in (part["DropTop"], part["DropBottom"]):
        obj.location = (0, 0, 0)
    for name in ("Machine", "Drop"):
        part[name] = bpy.data.objects.new(name, None)
        bpy.context.collection.objects.link(part[name])
    for i in range(16):
        obj = bulb if i == 0 else bpy.data.objects.new(f"Bulb_{i}", bulb.data)
        if i:
            bpy.context.collection.objects.link(obj)
        a = math.tau * i / 16
        obj.location = P(math.sin(a) * 0.885, 2.47, math.cos(a) * 0.885)
        obj.parent = part["Roof"]
    part["Flame"].parent = part["Roof"]
    for name in ("Body", "Knob", "Flap", "Roof", "LanternL", "LanternR", "Glass"):
        part[name].parent = part["Machine"]
    for name in ("DropTop", "DropBottom"):
        part[name].parent = part["Drop"]
    part["Drop"].location = P(0.03, CAPSULE_R + 0.235, 0.95)
    for obj in part.values():
        obj["home"] = obj.location.copy()
    animate(part)
    for obj in part.values():
        del obj["home"]
    bpy.ops.object.select_all(action="SELECT")
    for obj in bpy.context.scene.objects:
        if obj.type in ("CAMERA", "LIGHT"):
            obj.select_set(False)
    bpy.ops.export_scene.gltf(filepath=str(STORE / "machine.glb"), export_format="GLB", use_selection=True,
                              export_animation_mode="NLA_TRACKS", export_image_format="WEBP", export_image_quality=88,
                              export_force_sampling=True, export_optimize_animation_size=True,
                              export_optimize_animation_keep_anim_object=False)
    print("triangles", sum(len(p.vertices) - 2 for o in part.values() if o.type == "MESH" for p in o.data.polygons))


if __name__ == "__main__":
    main()
