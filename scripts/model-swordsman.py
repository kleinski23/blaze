"""Build original joint-local Swordsman meshes with Blender's background executable."""

import math
import sys
from pathlib import Path

import bpy


def material(name, hex_color, roughness, metallic=0.0):
    def linear(channel):
        value = int(channel, 16) / 255
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4

    color = tuple(linear(hex_color[index:index + 2]) for index in (0, 2, 4)) + (1.0,)
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = color
    mat.use_nodes = True
    shader = mat.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = roughness
    shader.inputs["Metallic"].default_value = metallic
    return mat


def point(x, y, z):
    # Blender Z up, -Y forward. glTF export converts this to the game's +Y up, +Z forward.
    return x, -z, y


def mesh(name, vertices, faces, mat):
    data = bpy.data.meshes.new(name)
    data.from_pydata([point(*vertex) for vertex in vertices], [], faces)
    data.update()
    obj = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    return obj


def loft(name, rings, mat, segments=24):
    """Anatomical cross-sections ordered bottom to top as height, width radius, depth radius, depth."""
    vertices = []
    for height, width, depth, center in rings:
        for segment in range(segments):
            angle = math.tau * segment / segments
            vertices.append((width * math.cos(angle), height, center + depth * math.sin(angle)))
    faces = [tuple(range(segments))]
    for row in range(len(rings) - 1):
        for column in range(segments):
            a = row * segments + column
            b = row * segments + (column + 1) % segments
            faces.append((a, a + segments, b + segments, b))
    faces.append(tuple(reversed(range(len(vertices) - segments, len(vertices)))))
    obj = mesh(name, vertices, faces, mat)
    for poly in obj.data.polygons:
        poly.use_smooth = len(poly.vertices) == 4
    return obj


def panel(name, outline, depth, thickness, mat, bevel=0.006):
    vertices = [(x, y, depth + dz) for dz in (-thickness * 0.5, thickness * 0.5) for x, y in outline]
    count = len(outline)
    faces = [tuple(reversed(range(count))), tuple(range(count, count * 2))]
    faces.extend((i, (i + 1) % count, (i + 1) % count + count, i + count) for i in range(count))
    obj = mesh(name, vertices, faces, mat)
    modifier = obj.modifiers.new("Bright edge", "BEVEL")
    modifier.width = bevel
    modifier.segments = 3
    normal = obj.modifiers.new("Weighted normals", "WEIGHTED_NORMAL")
    normal.keep_sharp = True
    return obj


def oval(name, center, radii, mat):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=20, ring_count=12, location=point(*center))
    obj = bpy.context.object
    obj.name = name
    obj.scale = point(radii[0], radii[1], -radii[2])
    obj.data.materials.append(mat)
    for poly in obj.data.polygons:
        poly.use_smooth = True
    return obj


def cord(name, coordinates, radius, mat):
    curve = bpy.data.curves.new(name, "CURVE")
    curve.dimensions = "3D"
    curve.resolution_u = 12
    curve.bevel_depth = radius
    curve.bevel_resolution = 3
    curve.use_fill_caps = True
    spline = curve.splines.new("BEZIER")
    spline.bezier_points.add(len(coordinates) - 1)
    for control, coordinate in zip(spline.bezier_points, coordinates, strict=True):
        control.co = point(*coordinate)
        control.handle_left_type = control.handle_right_type = "AUTO"
    obj = bpy.data.objects.new(name, curve)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    return obj


def rivets(points, mat):
    for location in points:
        oval("Peened rivet", location, (0.009, 0.009, 0.005), mat)


def export(output, name, model, *, join=False):
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    model()
    bpy.ops.object.select_all(action="SELECT")
    bpy.context.view_layer.objects.active = bpy.context.selected_objects[0]
    bpy.ops.object.convert(target="MESH")
    if join:
        bpy.ops.object.join()
        bpy.context.object.name = name
    bpy.ops.export_scene.gltf(
        filepath=str(output / f"{name}.glb"),
        export_format="GLB",
        export_apply=True,
        export_animations=False,
        export_cameras=False,
        export_lights=False,
    )


bpy.ops.wm.read_factory_settings(use_empty=True)
cloth = material("Blue-grey wool", "313E4B", 0.94)
seam = material("Wool seam", "667477", 0.91)
leather = material("Oiled brown leather", "493426", 0.82)
edge = material("Leather edge", "765438", 0.87)
iron = material("Tempered steel", "7D8990", 0.42, 0.60)
steel = material("Darkened steel", "485761", 0.48, 0.58)
brass = material("Aged brass", "A7804D", 0.44, 0.53)
skin = material("Skin", "B47B60", 0.73)
skin_shadow = material("Skin undertone", "965E4B", 0.78)
hair = material("Dark chestnut hair", "382C29", 0.78)
stubble = material("Close-trim beard", "4D3931", 0.89)
eye_white = material("Eye sclera", "CFBBA5", 0.63)
iris = material("Hazel iris", "464936", 0.57)
pupil = material("Pupil", "181716", 0.55)


def head():
    skull = loft("Jaw and cranium", [
        (-0.046, .066, .071, -.024), (.006, .068, .076, -.015),
        (.037, .061, .068, .022), (.052, .082, .084, .010),
        (.083, .103, .098, -.004), (.125, .111, .112, -.012),
        (.168, .108, .107, -.018), (.204, .109, .113, -.022),
        (.239, .103, .106, -.028), (.269, .078, .080, -.033),
        (.286, .035, .036, -.034),
    ], skin, 40)
    oval("Nasal bridge", (0, .152, .090), (.025, .055, .033), skin)
    oval("Nose tip", (0, .127, .120), (.026, .020, .024), skin)
    oval("Lower lip", (0, .087, .093), (.031, .009, .009), skin_shadow)
    cord("Mouth crease", [(-.031,.091,.092),(0,.089,.102),(.031,.091,.092)], .003, stubble)
    for side in (-1, 1):
        oval("Ear", (side*.105,.139,-.023), (.024,.043,.032), skin)
        oval("Concha", (side*.121,.139,-.010), (.010,.024,.014), skin_shadow)
        oval("Eye white", (side*.047,.167,.080), (.028,.013,.016), eye_white)
        oval("Hazel iris", (side*.047,.166,.094), (.012,.011,.005), iris)
        oval("Pupil", (side*.047,.166,.099), (.005,.007,.002), pupil)
        cord("Upper lid", [(side*.023,.166,.095),(side*.046,.178,.097),(side*.073,.167,.078)], .004, skin_shadow)
        cord("Brow", [(side*.021,.193,.095),(side*.047,.198,.093),(side*.078,.188,.077)], .005, hair)
        cord("Cheekbone", [(side*.074,.139,.072),(side*.092,.148,.053),(side*.102,.143,.021)], .009, skin)
        cord("Jawline", [(side*.075,.073,.052),(side*.048,.052,.080),(side*.016,.043,.084)], .010, stubble)
        cord("Temple hair", [(side*.101,.151,-.041),(side*.102,.210,-.049),(side*.083,.249,-.060)], .020, hair)
    loft("Hair cap", [(.194,.109,.108,-.038),(.226,.114,.112,-.035),(.251,.104,.103,-.037),(.279,.080,.071,-.044),(.295,.039,.033,-.049)], hair, 32)
    for lane in range(7):
        x = -.078 + lane * .023
        cord("Combed lock", [(x,.226,.064),(x+.022,.259,.026),(x+.022,.282,-.056)], .010, hair)
    skull.name = "Sculpted head"


def pelvis():
    loft("Tunic skirt", [(-.22,.231,.155,.005),(-.17,.226,.155,.003),(-.045,.204,.135,0),(.10,.193,.122,0)], cloth)
    loft("Sword belt", [(.008,.215,.145,0),(.025,.217,.147,0),(.070,.210,.142,0)], leather)
    panel("Buckle", [(-.043,.02),(.039,.02),(.047,.063),(-.047,.064)], .148, .018, brass)
    panel("Buckle inset", [(-.029,.033),(.027,.033),(.029,.054),(-.029,.054)], .159, .008, leather, .002)
    for side in (-1, 1):
        cord("Tunic opening", [(side*.023,.003,.148),(side*.027,-.125,.155),(side*.031,-.218,.154)], .004, seam)
        for row in range(3):
            y = -.044 - row * .045
            panel("Overlapping tasset", [(-.13,y-.060),(.11,y-.060),(.135,y),(-.15,y)], .147 - row * .008, .022, steel).location.x = side*.105
            rivets([(side*.068,y-.008,.165),(side*.196,y-.011,.164)], brass)


def chest():
    loft("Fitted gambeson", [(-.09,.164,.119,0),(.02,.176,.133,0),(.14,.188,.136,0),(.27,.231,.156,0),(.39,.249,.147,0),(.47,.218,.124,0),(.52,.139,.087,0)], cloth)
    loft("Collar and gorget", [(.448,.168,.115,0),(.476,.148,.099,0),(.513,.123,.087,0),(.531,.120,.082,0)], steel)
    loft("Undershirt collar", [(.508,.095,.075,0),(.553,.083,.069,0)], leather)
    for side in (-1, 1):
        for index in range(3):
            x = side * (.045 + index * .042)
            cord("Quilted seam", [(x,-.065,.117),(x,.16,.139),(x,.34,.154),(x,.45,.115)], .0035, seam)


def upper_arm():
    loft("Sleeve", [(-.31,.064,.061,0),(-.20,.081,.071,0),(-.09,.093,.091,0),(.01,.102,.089,0),(.063,.081,.072,0)], cloth)
    shell = loft("Forged pauldron", [(-.112,.115,.111,.015),(-.075,.134,.114,.012),(.002,.138,.119,.006),(.059,.115,.101,0),(.086,.067,.064,-.008)], iron)
    shell.rotation_euler.y = math.radians(8)
    for index in range(2):
        y = -.094 - index * .046
        loft("Shoulder lame", [(y-.049,.103-index*.009,.109,.01),(y-.018,.12-index*.009,.115,.009),(y,.099-index*.008,.100,0)], steel)
        rivets([(-.062,y-.014,.105),(.062,y-.014,.105)], brass)


def forearm():
    loft("Forearm and wrapped bracer", [(-.27,.049,.049,0),(-.19,.056,.061,0),(-.10,.074,.069,0),(-.028,.077,.073,0),(.024,.065,.067,0)], leather)
    panel("Vambrace", [(-.046,-.236),(.035,-.244),(.061,-.13),(.064,-.032),(-.069,-.030),(-.064,-.12)], .064, .027, iron)
    for y in (-.215,-.070):
        loft("Bracer strap", [(y-.013,.065,.082,.005),(y+.016,.068,.083,.005)], steel)
        rivets([(0,y,.096)], brass)


def hand():
    loft("Glove palm", [(-.060,.048,.045,0),(-.025,.066,.048,0),(.028,.048,.042,0),(.071,.045,.043,0)], leather)
    for index in range(4):
        x = -.047 + index * .030
        cord("Curled finger", [(x,.012,.036),(x,-.042,.050),(x,-.068,.033),(x,-.049,.005)], .014, edge)
    cord("Thumb", [(.05,.045,.028),(.070,.017,.051),(.056,-.026,.066)], .019, leather)


def thigh():
    loft("Wool trousers", [(-.466,.071,.074,0),(-.385,.075,.079,.003),(-.25,.084,.101,0),(-.10,.104,.105,.002),(.029,.111,.107,0)], cloth)
    cord("Trouser seam", [(.074,-.44,0),(.092,-.244,.004),(.106,-.05,.007)], .004, seam)


def boot():
    loft("Boot shaft", [(-.405,.079,.086,.006),(-.320,.072,.068,0),(-.230,.083,.084,0),(-.082,.098,.090,.005),(.039,.092,.086,0)], leather)
    panel("Shin plate", [(-.054,-.333),(.047,-.333),(.077,-.114),(.064,-.05),(-.063,-.05),(-.079,-.107)], .082, .029, steel)
    panel("Knee cop", [(-.072,-.061),(.064,-.067),(.099,-.011),(.064,.054),(-.062,.059),(-.096,.008)], .089, .039, iron)
    rivets([(-.053,-.119,.106),(.057,-.119,.106)], brass)


def foot():
    loft("Toe and sole", [(-.099,.095,.147,.064),(-.079,.100,.153,.062),(-.057,.096,.150,.063),(-.025,.091,.138,.056),(.002,.073,.108,.034),(.036,.062,.068,.008)], leather)
    loft("Welt", [(-.102,.096,.148,.064),(-.089,.101,.154,.063),(-.078,.101,.154,.062)], edge)


def helmet():
    loft("Riveted skull cap", [(.012,.121,.123,-.015),(.041,.127,.131,-.015),(.082,.120,.122,-.018),(.123,.099,.099,-.024),(.153,.061,.068,-.032),(.165,.023,.033,-.037)], steel, 36)
    loft("Forged brow band", [(.014,.124,.126,-.014),(.043,.129,.133,-.016),(.057,.127,.130,-.016)], iron, 36)
    cord("Crown ridge", [(0,.036,.121),(0,.110,.085),(0,.166,-.026),(0,.132,-.101)], .009, iron)
    panel("Nasal plate", [(-.020,-.080),(.019,-.084),(.032,.035),(.023,.057),(-.024,.057),(-.031,.036)], .121, .025, iron, .004)
    for side in (-1, 1):
        panel("Cheek guard", [(-.026,-.095),(.029,-.096),(.039,-.030),(.027,.018),(-.032,.016)], .028, .083, steel).location.x = side*.105
        rivets([(side*.074,.032,.099),(side*.109,.029,.060)], brass)
    rivets([(0,.031,.140)], brass)


def cuirass():
    loft("Breast and back plates", [(-.235,.171,.125,0),(-.156,.182,.140,.007),(-.06,.206,.154,.011),(.063,.231,.167,.011),(.154,.241,.163,.012),(.222,.207,.132,.005),(.240,.149,.090,0)], steel, 32)
    for y in (-.224,-.172):
        loft("Articulated waist lame", [(y-.046,.175,.136,.003),(y-.024,.187,.143,.007),(y,.178,.136,.007)], iron)
    breast = [(-.15,-.095),(0,-.184),(.15,-.095),(.206,.095),(.18,.182),(.065,.206),(-.065,.206),(-.18,.182),(-.206,.095)]
    panel("Front plate", breast, .153, .045, iron)
    cord("Keel", [(0,-.172,.179),(0,-.038,.187),(0,.104,.188),(0,.196,.176)], .007, steel)
    for side in (-1,1):
        strap = [(-.026,-.13),(.022,-.13),(.023,.19),(-.028,.19)]
        band = panel("Shoulder strap", strap, .179, .014, leather, .004)
        band.location.x = side*.146
        panel("Strap buckle", [(-.026,.082),(.026,.082),(.026,.125),(-.026,.125)], .193, .012, brass, .003).location.x = side*.146
        rivets([(side*.146,-.087,.197),(side*.146,.156,.196)], brass)


def sword():
    loft("Wrapped hilt", [(-.132,.038,.034,0),(-.078,.034,.038,0),(.056,.033,.038,0),(.123,.036,.035,0)], leather)
    cord("Leather wrap", [(math.cos(i*.62)*.035,-.078+i*.005,math.sin(i*.62)*.039) for i in range(34)], .005, edge)
    oval("Pommel", (0,-.142,0), (.052,.045,.042), steel)
    cord("Curved guard", [(-.143,.144,0),(-.077,.124,0),(0,.139,0),(.077,.124,0),(.143,.144,0)], .024, brass)
    panel("Tempered blade", [(-.089,.153),(.089,.153),(.075,.652),(.047,.788),(0,.894),(-.047,.788),(-.075,.652)], 0, .042, iron, .013)
    panel("Forged fuller", [(-.029,.19),(.029,.19),(.022,.662),(0,.748),(-.022,.662)], .023, .007, steel, .002)


def shield():
    outline = [(0,-.395),(.192,-.266),(.264,-.057),(.265,.253),(.185,.344),(-.185,.344),(-.265,.253),(-.264,-.057),(-.192,-.266)]
    panel("Steam-bent shield boards", outline, .110, .075, leather, .013)
    panel("Forged rim", [(x*.99,y*.99) for x,y in outline], .153, .040, iron, .012)
    panel("Painted face", [(x*.88,y*.89) for x,y in outline], .177, .025, cloth, .007)
    cord("Split-reed heraldry", [(-.105,.075,.193),(0,-.041,.195),(.105,.075,.193)], .012, brass)
    cord("Reed stem", [(0,-.14,.195),(0,-.015,.196),(0,.158,.194)], .012, brass)
    rivets([(x*.91,y*.91,.182) for x,y in outline], brass)
    oval("Shield boss", (0,-.019,.199), (.055,.055,.037), steel)


def tabard():
    field = material("Guild blue wool", "244952", 0.94)
    hem = material("Ochre embroidery", "BB925B", 0.84)
    sections = [
        (0, .105, .020), (-.065, .099, .042),
        (-.135, .090, .057), (-.214, .076, .061),
    ]
    vertices = [(side * width, y, z + fold) for y, width, z in sections for side, fold in [(-1, 0), (-0.44, .011), (0, 0), (0.43, .010), (1, 0)]]
    faces = [(row * 5 + col, (row + 1) * 5 + col, (row + 1) * 5 + col + 1, row * 5 + col + 1) for row in range(3) for col in range(4)]
    fabric = mesh("Folded wool tabard", vertices, faces, field)
    fabric.modifiers.new("Wool thickness", "SOLIDIFY").thickness = .008
    for side in (-1, 1):
        cord("Stitched hem", [(side*(width-.009),y,z+.004) for y,width,z in sections], .004, hem)
    cord("Split reed", [(-.042,-.091,.059),(0,-.140,.065),(.042,-.091,.059)], .004, hem)
    cord("Reed stem", [(0,-.169,.067),(0,-.101,.055),(0,-.072,.049)], .004, hem)


models = {
    "pelvis": pelvis, "chest": chest, "head": head, "upper-arm": upper_arm,
    "forearm": forearm, "hand": hand, "thigh": thigh, "boot": boot, "foot": foot,
    "helmet": helmet, "cuirass": cuirass, "sword": sword, "shield": shield, "tabard": tabard,
}
if __name__ == "__main__":
    output_dir, *parts = sys.argv[sys.argv.index("--") + 1:]
    output = Path(output_dir).resolve()
    output.mkdir(parents=True, exist_ok=True)
    for name in parts or models:
        export(output, name, models[name])
