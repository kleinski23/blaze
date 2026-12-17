"""Author the original Orchard Farm GLBs in a headless Blender session."""

import math
import runpy
import sys
from pathlib import Path

import bpy


source = runpy.run_path(str(Path(__file__).with_name("model-swordsman.py")))
material, mesh, loft, panel, oval, cord, point, export = (
    source[name] for name in ("material", "mesh", "loft", "panel", "oval", "cord", "point", "export")
)
skin = source["skin"]
leather = material("Dulled boot leather", "624430", 0.83)
stitch = material("Natural flax stitching", "C6A875", 0.94)
denim = material("Indigo work trousers", "3C515C", 0.96)
shirt = material("Unbleached linen", "DFCB9E", 0.95)
cuff = material("Rolled linen cuff", "B9A476", 0.93)
vest = material("Washed sage canvas", "576B49", 0.94)
seam = material("Canvas edge", "879572", 0.94)
metal = material("Tool brass", "A5834B", 0.54, 0.42)


def box(name, center, size, mat, bevel=0.014, roll=0.0, *, grain_axis=None):
    x, y, z = center
    w, h, d = (length / 2 for length in size)
    sin, cos = math.sin(roll), math.cos(roll)
    corners = [(-w,-h),(w,-h),(w,h),(-w,h)]
    vertices = [(x + u*cos-v*sin, y+u*sin+v*cos, z+depth) for depth in (-d,d) for u,v in corners]
    faces = [(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    obj = mesh(name, vertices, faces, mat)
    if bevel:
        modifier = obj.modifiers.new("Softened edges", "BEVEL")
        modifier.width = bevel
        modifier.segments = 1
        obj.modifiers.new("Weighted normals", "WEIGHTED_NORMAL")
    uv = obj.data.uv_layers.new()
    for face in obj.data.polygons:
        for index, loop in enumerate(face.loop_indices):
            if grain_axis is None:
                uv.data[loop].uv = ((0,0),(1,0),(1,1),(0,1))[index]
            else:
                coords = [((value-origin)/length + .5) for value,origin,length in
                          zip(vertices[obj.data.loops[loop].vertex_index], center, size, strict=True)]
                axes = [axis for axis in (1,0,2)
                        if len({vertices[i][axis] for i in face.vertices}) > 1]
                along = grain_axis if grain_axis in axes else axes[0]
                across = next(axis for axis in axes if axis != along)
                uv.data[loop].uv = (coords[along], coords[across])
    return obj


def surface(mat, shade):
    """Bake material variation into a small tiling base-color image for glTF."""
    side = 128
    pixels = []
    base = tuple(mat.diffuse_color[:3])
    for row in range(side):
        for column in range(side):
            factor = shade(column / side, row / side)
            pixels.extend((*[max(0.0, min(1.0, value * factor)) for value in base], 1.0))
    image = bpy.data.images.new(f"{mat.name} grain", side, side, alpha=False, float_buffer=True)
    image.pixels.foreach_set(pixels)
    image.pack()
    shader = mat.node_tree.nodes.get("Principled BSDF")
    texture = mat.node_tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    mat.node_tree.links.new(texture.outputs["Color"], shader.inputs["Base Color"])


def farmer_head():
    lip = material("Warm lip tone", "995E49", .86)
    crease = material("Warm facial shadow", "704635", .93)
    hair = material("Chestnut hair", "513526", .9)
    eye = material("Warm ivory sclera", "DFD6BE", .67)
    iris = material("Moss brown iris", "575637", .55)
    pupil = material("Pupil", "221E18", .4)
    profile = [
        (-.052,.061,.066,-.024), (.011,.066,.064,-.018), (.045,.077,.074,-.007),
        (.073,.089,.084,-.008), (.094,.097,.089,-.008), (.115,.104,.096,-.009),
        (.134,.110,.103,-.012), (.151,.110,.107,-.015), (.168,.108,.110,-.016),
        (.186,.107,.111,-.019), (.208,.104,.109,-.023), (.23,.098,.103,-.027),
        (.258,.077,.082,-.030), (.274,.045,.049,-.034),
    ]
    head = loft("Farmer cheek, jaw and nose mesh", profile, skin, 64)

    def form(x,y,cx,cy,rx,ry):
        return math.exp(-((x-cx)/rx)**2 - ((y-cy)/ry)**2)

    for vertex in head.data.vertices:
        x, negative_z, y = vertex.co
        front = max(0., min(1., -negative_z / .065))
        side = abs(x)
        depth = (
            .033*form(x,y,0.,.131,.023,.026)
            + .023*form(x,y,0.,.117,.033,.013)
            + .021*form(side,y,.071,.134,.034,.027)
            + .011*form(side,y,.061,.190,.040,.020)
            - .014*form(side,y,.047,.166,.027,.015)
            + .011*form(x,y,0.,.085,.056,.021)
        )
        vertex.co.y -= front * depth
    head.modifiers.new("Smooth facial planes", "SUBSURF").levels = 2

    for side in (-1,1):
        oval("Outer ear", (side*.107,.136,-.021), (.021,.035,.023), skin)
        oval("Ear recess", (side*.121,.140,-.009), (.009,.018,.011), lip)
        oval("Inset eye", (side*.046,.166,.075), (.024,.011,.014), eye)
        oval("Iris", (side*.044,.165,.087), (.010,.010,.004), iris)
        oval("Pupil", (side*.044,.165,.091), (.0045,.006,.002), pupil)
        cord("Upper eyelid", [(side*.023,.165,.084),(side*.045,.176,.090),
             (side*.068,.167,.072)], .0041, crease)
        cord("Lower eyelid", [(side*.024,.165,.083),(side*.045,.157,.088),
             (side*.068,.167,.072)], .0031, skin)
        cord("Tapered brow", [(side*.021,.192,.095),(side*.046,.197,.096),
             (side*.078,.190,.075)], .0044, hair)
        oval("Nostril shadow", (side*.015,.115,.109), (.007,.0035,.004), crease)
        cord("Sideburn", [(side*.101,.151,-.029),(side*.104,.191,-.041),
             (side*.094,.224,-.063)], .012, hair)
    cord("Lip line", [(-.030,.089,.084),(-.012,.092,.096),(0,.090,.099),
         (.013,.093,.096),(.032,.092,.082)], .0026, crease)
    oval("Lower lip", (.001,.084,.091), (.026,.0065,.010), lip)
    loft("Short swept hair", [(.180,.097,.089,-.041),(.216,.107,.105,-.033),
         (.251,.100,.096,-.038),(.280,.068,.065,-.048)], hair, 40)


def torso():
    loft("Linen shirt", [(-.09,.161,.120,0),(.05,.172,.129,0),(.23,.195,.140,0),(.39,.225,.135,0),(.46,.218,.107,0),(.52,.128,.085,0)], shirt)
    loft("Fitted canvas vest", [(-.08,.167,.126,0),(.06,.181,.134,0),(.22,.201,.146,0),(.35,.227,.143,0),(.443,.211,.108,0)], vest)
    open_neck = [(-.071,.516),(.071,.516),(.082,.455),(0,.379),(-.082,.455)]
    panel("Open collar", list(reversed(open_neck)), .110, .018, shirt)
    for side in (-1,1):
        cord("Workwear placket", [(side*.04,-.06,.128),(side*.045,.18,.148),(side*.055,.38,.142),(side*.086,.451,.118)], .006, seam)
        x = side * .115
        panel("Patch pocket", [(x-.048,.11),(x+.045,.11),(x+.055,.22),(x-.052,.22)], .145, .023, seam)
        cord("Stitched pocket top", [(x-.045,.207,.158),(x,.202,.162),(x+.046,.207,.158)], .0036, stitch)
    for y in (.04,.12,.20,.28,.35):
        oval("Horn button", (0,y,.153), (.012,.010,.006), leather)


def waist():
    loft("High-waisted trousers", [(-.20,.198,.124,0),(-.12,.205,.134,0),(-.025,.199,.134,0),(.09,.170,.122,0)], denim)
    loft("Leather belt", [(.024,.175,.129,0),(.044,.177,.131,0),(.067,.172,.126,0)], leather)
    box("Belt buckle", (0,.044,.137), (.077,.047,.021), metal, .005)
    box("Belt tongue", (0,.044,.150), (.055,.013,.006), leather, .002)
    for side in (-1,1):
        cord("Pocket rim", [(side*.052,.010,.132),(side*.10,-.038,.135),(side*.162,-.043,.095)], .005, stitch)
        cord("Belt loop", [(side*.127,.007,.105),(side*.125,.047,.113),(side*.12,.082,.102)], .009, denim)


def sleeve():
    loft("Rolled work sleeve", [(-.223,.061,.058,0),(-.185,.082,.076,0),(-.104,.089,.084,0),(.013,.105,.094,0),(.072,.072,.064,0)], shirt)
    loft("Turned cuff", [(-.198,.072,.068,0),(-.172,.090,.081,0),(-.129,.084,.079,0)], cuff)
    cord("Shoulder seam", [(-.075,-.035,.057),(0,.043,.079),(.078,-.033,.062)], .005, stitch)
    loft("Upper arm below sleeve", [(-.32,.057,.054,0),(-.246,.066,.062,0),(-.192,.063,.058,0)], skin)


def forearm():
    loft("Tapered forearm", [(-.27,.043,.041,0),(-.19,.044,.050,0),(-.103,.057,.054,0),(-.021,.058,.055,0),(.031,.052,.050,0)], skin)
    loft("Gardening glove cuff", [(-.27,.047,.046,0),(-.23,.049,.047,0)], leather)


def thigh():
    loft("Work trouser thigh", [(-.466,.070,.075,0),(-.386,.079,.079,0),(-.25,.089,.094,0),(-.12,.096,.104,0),(.041,.105,.105,0)], denim)
    cord("Trouser outside felled seam", [(.073,-.425,.011),(.084,-.258,.015),(.097,-.06,.017)], .0037, stitch)


def shin():
    loft("Trouser leg", [(-.289,.066,.068,.005),(-.192,.082,.082,0),(-.09,.087,.085,0),(.043,.083,.082,0)], denim)
    loft("Leather boot shaft", [(-.402,.074,.079,.003),(-.344,.077,.072,0),(-.26,.070,.073,0),(-.220,.077,.076,0)], leather)
    loft("Folded boot collar", [(-.275,.077,.081,0),(-.249,.081,.085,0),(-.221,.077,.079,0)], cuff)
    for y in (-.296,-.324,-.351):
        cord("Boot lacing", [(-.036,y,.071),(0,y-.015,.084),(.033,y,.069)], .004, stitch)


def hat():
    linen = material("Sun-faded field hat", "C6A873", .95)
    braid = material("Woven brim cord", "95774C", .92)
    loft("Woven brim", [(.220,.158,.143,.015),(.234,.186,.173,.019),(.243,.189,.177,.018),(.251,.142,.131,.003)], linen, 40)
    loft("Blocked hat crown", [(.239,.125,.126,-.012),(.260,.123,.122,-.015),(.322,.114,.112,-.024),(.358,.093,.090,-.037),(.367,.065,.067,-.035)], linen, 36)
    loft("Sage hat band", [(.257,.128,.127,-.015),(.277,.125,.125,-.018)], vest, 36)
    for radius in [.167,.179]:
        stitch_line = cord("Stitched brim", [(radius*math.cos(i*math.tau/24),.246,(radius-.011)*math.sin(i*math.tau/24)+.016) for i in range(25)], .0035, braid)
        stitch_line.data.resolution_u = 3
        stitch_line.data.bevel_resolution = 1


def sailboat():
    hull_paint = material("Weathered blue-green hull", "3D6965", .79)
    cedar = material("Oiled deck cedar", "A0734C", .84)
    deck = material("Cedar deck boards", "A0734C", .84)
    dark = material("Rubbing strake", "57402F", .88)
    linen = material("Dressed sailcloth", "E7D4AB", .92)
    seam = material("Sail seam", "BEAA7E", .93)
    trim = material("Cream waterline", "C7B786", .87)
    surface(deck, lambda u,v: .96 + .10*math.sin(math.tau*(7*u+.4*math.sin(math.tau*v)))+.035*math.sin(math.tau*(17*u+v)))
    stations = [(-1.58,.32,.105,-.34),(-1.32,.60,.112,-.43),(-.75,.74,.106,-.49),(.0,.78,.09,-.53),(.72,.66,.125,-.45),(1.37,.41,.19,-.31),(1.73,.13,.24,-.16),(1.83,.027,.27,-.064)]
    cross = [(-1,1),(-.91,.75),(-.68,.41),(-.36,.15),(0,0),(.36,.15),(.68,.41),(.91,.75),(1,1)]
    vertices = [(beam*factor, keel+(rim-keel)*rise, z) for z,beam,rim,keel in stations for factor,rise in cross]
    n = len(cross)
    faces = [(row*n+i,row*n+i+1,(row+1)*n+i+1,(row+1)*n+i) for row in range(len(stations)-1) for i in range(n-1)]
    faces.extend([tuple(reversed(range(n))), tuple(range(len(vertices)-n,len(vertices)))])
    hull = mesh("Fair planked hull", vertices, faces, hull_paint)
    # The joined export inherits the hull's active UV layer for the cedar boards.
    hull.data.uv_layers.new(name="UVMap")
    for face in hull.data.polygons:
        face.use_smooth = len(face.vertices) == 4
    for side in (-1,1):
        cord("Cedar gunwale", [(side*beam, rim+.025,z) for z,beam,rim,_ in stations], .034, cedar)
        cord("Cream sheer stripe", [(side*beam*.985,rim-.051,z) for z,beam,rim,_ in stations], .017, trim)
        for drop, width in [(.14,.953),(.248,.80)]:
            cord("Lapstrake seam", [(side*beam*width, max(keel+.041,rim-drop),z) for z,beam,rim,keel in stations], .015, dark)
    deck_sections = [(-1.45,.36),(-1.18,.56),(-.86,.68),(-.45,.73),(0,.735),(.39,.68),(.73,.58),(1.03,.46),(1.32,.31),(1.58,.14),(1.74,.03)]
    for row, (z0,w0) in enumerate(deck_sections[:-1]):
        z1,w1 = deck_sections[row+1]
        plank = mesh("Fitted deck board", [(-w0,-.017,z0),(w0,-.017,z0),(w1,-.017,z1-.015),(-w1,-.017,z1-.015)], [(3,2,1,0)], deck)
        ply = plank.modifiers.new("Deck thickness", "SOLIDIFY")
        ply.thickness=.047
        uv = plank.data.uv_layers.new(name="UVMap")
        for loop, point_uv in zip(uv.data, [(0,0),(1,0),(1,1),(0,1)], strict=True):
            loop.uv=point_uv
    for z in [-1.11,.78]:
        box("Cross bench", (0,.13,z), (1.16,.09,.26), cedar, .019)
        for side in [-.38,.38]:
            box("Bench cleat", (side,.06,z), (.08,.162,.15), dark, .013)
    cord("Mast", [(0,-.08,.93),(0,1.25,.93),(0,2.56,.93)], .037, dark)
    cord("Tiller", [(0,-.08,-1.62),(.10,.13,-1.51),(.23,.13,-1.07)], .028, cedar)
    box("Rudder", (0,-.275,-1.63), (.065,.49,.22), dark, .020)
    for side in [-.32,.32]:
        box("Mooring cleat", (side,.175,-1.27), (.165,.07,.059), dark, .019)
    cord("Gaff", [(0,2.16,.94),(-.52,2.06,.88),(-.90,1.92,.83)], .024, cedar)
    cord("Boom", [(0,.77,.94),(-.73,.78,.86),(-1.34,.77,.75)], .023, cedar)
    vertices, faces = [], []
    for row in range(9):
        t = row/8
        span = 1.33 - .47*t
        for column in range(9):
            u = column/8
            x = -span*u
            y = .80 + t*(1.35 - u*.245) - math.sin(math.pi*u)*.114*(1-t)
            z = .94 - .16*u + math.sin(math.pi*u)*math.sin(math.pi*t)*.236
            vertices.append((x,y,z))
    for row in range(8):
        for col in range(8):
            i=row*9+col
            faces.append((i,i+9,i+10,i+1))
    sail=mesh("Bowed linen gaff sail",vertices,faces,linen)
    for poly in sail.data.polygons:
        poly.use_smooth=True
    for col in [0,4,8]:
        cord("Stitched sail panel", [(x,y,z+.012) for x,y,z in vertices[col::9]],.0055,seam)
    for row in [0,8]:
        cord("Sail seam binding", [(x,y,z+.008) for x,y,z in vertices[row*9:row*9+9]],.007,seam)
    cord("Sheet line", [(-1.34,.79,.75),(-.81,.43,.22),(-.41,.16,-.90)], .009, seam)
    cord("Mooring rope coil", [(.36+math.cos(i*.43)*(.15-i*.0015),.035,-.49+math.sin(i*.43)*(.14-i*.0015)) for i in range(42)], .011, seam)


if __name__ == "__main__":
    output_dir, *parts = sys.argv[sys.argv.index("--")+1:]
    output = Path(output_dir).resolve()
    output.mkdir(parents=True, exist_ok=True)
    models = {
        "farmer-chest": torso, "farmer-waist": waist, "farmer-sleeve": sleeve,
        "farmer-forearm": forearm, "farmer-thigh": thigh, "farmer-shin": shin, "farmer-hat": hat,
        "sailboat": sailboat, "farmer-head": farmer_head,
    }
    for name in parts or models:
        export(output, name, models[name], join=True)
