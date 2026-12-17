"""Build interchangeable Orchard supplier parts in centimetres, export in metres."""
import math
import runpy
from contextlib import contextmanager
from pathlib import Path

import bpy
from mathutils import Vector

farm = runpy.run_path(str(Path(__file__).with_name("model-farm.py")))
material, loft, oval, cord, panel, box, point = (
    farm[key] for key in ("material", "loft", "oval", "cord", "panel", "box", "point")
)
brass, stitch, leather = (farm[key] for key in ("metal", "stitch", "leather"))
skin = material("Skin", "EEAD7C", .78)
lip = material("Blush", "C8795A", .82)
ink = material("Lashes", "321C19", .75)
white = material("Ivory", "FFF3DF", .55)
iris = material("Iris", "965127", .38)
hair = material("Hair", "49271F", .69)
lock = material("Hair highlights", "693A29", .67)
sage = material("Pine canvas", "395550", .92)
trim = material("Folded canvas", "506E65", .9)
tee = material("Oat cotton", "F5DFB9", .93)
pants = material("Coffee twill", "564039", .94)
pocket = material("Cargo flaps", "6C5042", .93)
tan = material("Saddle", "A56840", .78)
sole = material("Rubber", "352925", .9)
thread = material("Honey thread", "D5A36A", .87)
shine = material("Chestnut glints", "945837", .6)
welt = material("Saddle edging", "392319", .8)
output = Path(__file__).resolve().parents[1] / "assets/farm"


@contextmanager
def part(name, pivot):
    bpy.ops.object.select_all(action="DESELECT")
    before = set(bpy.context.scene.objects)
    yield
    objects = sorted(set(bpy.context.scene.objects) - before, key=lambda obj: obj.name)
    for obj in objects:
        obj.select_set(True)
        if obj.type == "CURVE":
            obj.data.resolution_u = 4
            obj.data.bevel_resolution = 1
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.convert(target="MESH")
    if len(objects) > 1:
        bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = obj.data.name = name
    bpy.context.scene.cursor.location = point(*pivot)
    bpy.ops.object.origin_set(type="ORIGIN_CURSOR")
    obj.location = tuple(value * .01 for value in point(*pivot))
    obj.scale *= .01
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)


def form(mat, rings, opening=0):
    obj = loft("Shape", [(y, w, d, z) for y, x, w, d, z in rings], mat, 32)
    for v in obj.data.vertices:
        row, col = divmod(v.index, 32)
        y, x, w, d, z = rings[row]
        if opening:
            angle = math.pi / 2 + opening + (math.tau - 2 * opening) * col / 31
            v.co = point(w * math.cos(angle), y, z + d * math.sin(angle))
        v.co.x += x
    if opening:
        import bmesh
        bm = bmesh.new()
        bm.from_mesh(obj.data)
        for face in list(bm.faces):
            if len(face.verts) > 4 or min(v.index % 32 for v in face.verts) == 0 and max(v.index % 32 for v in face.verts) == 31:
                bm.faces.remove(face)
        bm.to_mesh(obj.data)
        bm.free()
        obj.modifiers.new("Canvas", "SOLIDIFY").thickness = .65
    return obj


def strand(mat, rings):
    obj = form(mat, rings)
    obj.modifiers.new("Sweep", "SUBSURF").levels = 2


def fabric(mat, rings, creases):
    """Shape diagonal compression folds directly in the garment surface."""
    sections = []
    for a,b in zip(rings, rings[1:]):
        steps = math.ceil((b[0]-a[0]) * 1.5)
        for step in range(steps):
            sections.append(tuple(u+(v-u)*step/steps for u,v in zip(a,b)))
    sections.append(rings[-1])
    obj = form(mat, sections)
    for v in obj.data.vertices:
        y,x,w,d,z = sections[v.index//32]
        u = (v.co.x-x)/w
        depth = (-v.co.y-z)/d
        for height,slope,amount in creases:
            t = (y-height-u*slope)/1.2
            fold = amount*(math.exp(-t*t)-.63*math.exp(-(t-1.3)**2))
            v.co.y -= depth*fold
            v.co.x += u*fold*.5


head = (0, 145, 0)
hips = (0, 87, 0)
chest = (0, 102, 0)


def portrait(female):
    jaw = 8 if female else 9.5
    style = "Female" if female else "Male"
    with part("Head_"+style, head):
        form(skin, [(144,0,3,4,5),(146,0,jaw,8,3),(151,0,13,12,1),
                    (157,0,14,13,0),(164,0,14,13,0),(172,0,11,10,-1),(175,0,5,5,-1)])
        for s in (-1, 1):
            oval("Ear",(s*13.6,155,0),(2.5,3.5,2),skin)
            oval("Ear inset",(s*14.5,155,1.4),(1.1,2,.7),lip)
    if not female:
        shared_features()
    with part("Eyes_"+style, head):
        eyes(female)
    with part("Brows_"+style, head):
        for s in (-1, 1):
            cord("Brow",[(s*2.8,161.6,12.8),(s*6,162.6,11.96),(s*9,162,10)],.42 if female else .61,hair)
    hairstyle(female)


def shared_features():
    with part("Nose", head):
        oval("Tip",(0,153.6,12.8),(.87,.83,.85),skin)
    with part("Smile", head):
        cord("Smile",[(-3,150.6,12.7),(0,150,12.85),(3,150.8,12.7)],.19,leather)


def eyes(female):
    for s in (-1, 1):
        for j in range(3):
            x = 7+j*1.2
            oval("Freckle",(s*x,153.8+(j%2)*.48,12.7*math.sqrt(1-(x/13.65)**2)+.31),(.18,.15,.18),lip)
        cord("Lower lid",[(s*3.4,155.4,12.66),(s*5,154.8,12.38),(s*7.8,155.8,11.28)],.13,leather)
        oval("Amber fleck",(s*5+.52,155.97,13.06),(.38,.22,.12),thread)
        eye = oval("Eye",(s*5.35,157,11.9),(3,2.55 if female else 2.25,.83),white)
        eye.rotation_euler.z = s*.36
        oval("Iris",(s*5,157,12.49),(1.83,2.2,.65),iris)
        oval("Pupil",(s*5,157.35,12.96),(1.17,1.63,.39),ink)
        oval("Light",(s*5-.51,158.18,13.33),(.48,.48,.18),white)
        cord("Lid",[(s*2.5,158,13),(s*5,159.25,13),(s*8.6,158.5,10.6)],.37,ink)


def hairstyle(female):
    with part("Hair_Ponytail" if female else "Hair_Tousled", head):
        for i in range(-6,7):
            a = i*.245
            x,z = math.sin(a), -math.cos(a)
            strand(lock if i%3==0 else hair,[
                (148+abs(i)*1.2,13*x+2,.1,.1,14*z-1),
                (158,14*x,3,3,14*z-1),(168,15*x,3.6,3.5,14*z-1),
                (178,10*x,3,3,8*z-1),(180,0,.2,.2,-1)])
        oval("Crown",(0,169,-1),(16,11,15),hair)
        oval("Nape",(0,161,-6),(15,13,10),hair)
        for s in (-1, 1):
            strand(hair,[(151,s*12,.2,.2,7),(161,s*14,3,6,6),(172,s*11,5,7,3)])
            if female:
                strand(lock,[(141,s*12,.1,.1,10),(151,s*14,2.6,3,8),(161,s*13,3,4,7),(171,s*11,4,5,6)])
                continue
            for i in range(3):
                y = 154+i*6
                strand(lock if i==1 else hair,[(y,s*18,.1,.1,-4),(y+3,s*14,4,6,-5),(y+9,s*10,5,6,-6)])
        bangs = [(-14,158),(-9,161),(7,163),(14,157)] if female else [(-15,160),(-10,157),(-3,159),(10,161),(15,160)]
        for i,(x,y) in enumerate(bangs):
            root = x*.48+(-3 if female else 3)
            strand(shine,[(y+2,x,.04,.04,15-abs(x)*.31),
                          (y+7,x*.8+1,.52,.63,17.6-abs(x)*.23),
                          (172,root,.85,.72,15.3),(177,root*.5,.04,.04,9)])
            strand(lock if i%2 else hair,[(y,x,.12,.12,14-abs(x)*.32),
                (y+6,x*.8+1,4,3.6,14-abs(x)*.23),(173,x*.48+(-3 if female else 3),5,5,10),(178,-3 if female else 4,2,3,5)])
        if female:
            for j in (-1,1):
                strand(lock,[(136,7+j*4,.1,.1,-20),(148,j*5,3,3,-26),
                             (163,j*6,4,5,-24),(177,0,2,3,-18)])
            oval("Tie",(0,172,-15),(5,5,4),tan)
            strand(hair,[(134,8,.2,.2,-19),(145,1,6,5,-24),(163,0,9,7,-23),
                         (176,0,7,6,-20),(178,0,3,3,-17)])
        else:
            for i in range(3):
                strand(lock if i==1 else hair,[(171,i*6-5,5,6,3),(178,i*6-6,6,5,2),
                                               (181,i*6-10,3,3,1),(182+i,i*6-14,.1,.1,0)])


def outfit():
    with part("Body", hips):
        form(skin,[(81,0,14,9,0),(103,0,13,9,0),
                   (123,0,16,10,0),(132,0,17,9,0),(136,0,7,6,0),(147,0,6,6,0)])
    with part("Tee", chest):
        form(stitch,[(88.5,0,19.12,14.12,0),(89,0,19.12,14.12,0)])
        fabric(tee,[(88,0,19,14,0),(93,0,19,14,0),(101,0,17,12,0),
                    (124,0,19,13,0),(132,0,18,11,0),(136,0,7,7,0)],
               [(93,2,.52),(97,4,.65),(102,-2,.38)])
        form(stitch,[(135,0,9,8,0),(137,0,7,7,0)])
    with part("Jacket", chest):
        for y in (96,103,110,117,124):
            oval("Button rim",(-8.3,y,14.35),(1.1,1.1,.39),leather)
            oval("Button inset",(-8.3,y,14.96),(.39,.39,.09),tan)
        cord("Pocket seam",[(9,123,13.83),(9,116,13.83),(13,114.8,13.83),
                            (17,116,13.83),(17,123,13.83)],.13,thread)
        box("Pocket welt",(13,122.8,13.96),(9.4,1.1,.6),sage,.25)
        cord("Stem",[(13,116,14.1),(13,119,14.1)],.16,thread)
        oval("Bud",(13,120,14.1),(.45,1.25,.23),thread)
        for s in (-1,1):
            cord("Yoke",[(0,124,-16.1),(s*10,125,-14.4),(s*20,127,-6.8)],.24,trim)
            cord("Lapel seam",[(s*6.7,131,14.1),(s*11,127,14.1),(s*15.1,132,14.1)],.15,stitch)
        form(sage,[(91,0,22,16,0),(99,0,21,15,0),(105,0,20,15,0),
                   (125,0,23,16,0),(133,0,21,13,0),(137,0,9,9,0)],.33)
        form(trim,[(91,0,22.3,16.4,0),(93,0,22.3,16.4,0)],.33)
        for s in (-1,1):
            panel("Collar",[(s*x,y) for x,y in [(6,131),(11,126),(16,132),(8,138)]][::s],13,2,trim,.55)
            cord("Binding",[(s*7,92,15.2),(s*6.6,105,14.25),(s*7.5,125,15.3),(s*6,132,13)],.23,stitch)
        for y in range(96,127,7):
            oval("Snap",(-8.3,y,14.4),(.82,.82,.55),brass)
        box("Pocket",(13,119,12.6),(9,9,2.3),trim,.45)
        for s in (-1,1):
            leaf = oval("Sprout",(13+s,119,13.9),(.6,1.7,.25),stitch)
            leaf.rotation_euler.y = s*.66
    with part("Trousers_Waist", hips):
        form(pants,[(79,0,17,11,0),(84,0,19,13,0),(94,0,17,12,0)])
    for s,side in [(-1,"R"),(1,"L")]:
        shoulder = (s*20,129,0)
        elbow = (s*29,103,0)
        hip = (s*10,85,0)
        knee = (s*13,49,0)
        ankle = (s*15,12,0)
        with part("Arm_"+side,shoulder):
            form(skin,[(101,s*29,4,4,0),(127,s*19,5,5,0),(132,s*17,3,3,0)])
        with part("Sleeve_"+side,shoulder):
            for y,x,r in [(100,29.6,8.2),(104,28.5,8.4)]:
                form(trim if y<106 else sage,[(y-.8,s*x,r-.7,r,0),(y,s*x,r,r+.58,0),
                                              (y+.8,s*(x-.4),r-.6,r,0)])
            box("Sleeve tab",(s*34,104,6),(3.1,7,1),trim,.46,-s*.26)
            oval("Tab snap",(s*34.4,102.4,6.7),(.7,.7,.34),brass)
            fabric(sage,[(101,s*29,7,8,0),(106,s*28,8,9,0),(108,s*27,7,8,0),
                         (111,s*26,8,8,0),(126,s*21,8,9,0),(131,s*19,7,7,0),(134,s*17,4,5,0)],
                   [(108,s*2,.66),(112,-s*2,.78),(117,-s*3,.42)])
            form(trim,[(98,s*30,7,7,0),(103,s*29,8.3,9,0),(105,s*28,8,8,0)])
            form(tee,[(95,s*31,6,6,0),(99,s*30,7,7,0)])
        with part("Forearm_"+side,elbow):
            form(skin,[(77,s*35,3,3,1),(96,s*30,5,5,0),(105,s*28,4,4,0)])
        with part("Hand_"+side,(s*35,78,1)):
            oval("Palm",(s*35,75,1),(3.2,5,4),skin)
            oval("Thumb",(s*33,74,4.6),(1.6,3.5,1.7),skin)
            for i in range(4):
                oval("Finger",(s*35,70,3.6-i*1.7),(1.7,3.7-abs(i-1)*.55,1),skin)
        with part("Thigh_"+side,hip):
            form(skin,[(47,s*13,6,6,0),(84,s*9,8,8,0)])
        with part("Trousers_"+side,hip):
            box("Bellows",(s*19,66.6,13),(6.7,11.8,1.2),pants,.5)
            box("Pleat",(s*19,66.6,13.7),(2.1,11.4,.7),pocket,.28)
            box("Pocket strap",(s*19,71,13.9),(3,5,.8),pocket,.36)
            oval("Pocket stud",(s*19,70,14.46),(.69,.69,.31),brass)
            cord("Top stitch",[(s*16,72,13.62),(s*19,71.7,13.62),(s*22,72,13.62)],.14,thread)
            fabric(pants,[(46,s*13,9,10,0),(52,s*13,11,12,0),(57,s*12,10,11,0),
                          (73,s*11,11,13,0),(85,s*9,10,12,0),(89,s*9,8,10,0)],
                   [(51,-s*2,.84),(56,s*3,.68),(78,s*5,.48)])
            box("Cargo",(s*19,67,6),(7,16,14),pocket,1.4)
            box("Flap",(s*19,73,6),(8,5,15),leather,.7)
        with part("Shin_"+side,knee):
            form(skin,[(8,s*15,4,4,0),(38,s*14,6,6,0),(51,s*13,6,6,0)])
        with part("Jogger_"+side,knee):
            form(pocket,[(14,s*15,6.8,7.5,0),(18,s*15,7.1,8,0)])
            for i in range(16):
                a = math.tau*i/16
                cord("Rib",[(s*15+math.cos(a)*r,y,math.sin(a)*(r+.8))
                            for r,y in [(6.8,14),(7.1,18)]],.18,pants)
            fabric(pants,[(14,s*15,6,7,0),(19,s*15,7,8,0),(23,s*16,10,10,0),
                          (28,s*14,9,10,0),(34,s*14,10,11,0),(48,s*13,9,10,0),(51,s*13,8,9,0)],
                   [(22,s*1.5,1.1),(26,-s*3,.9),(32,-s*4,.62),(44,s*3,.72)])
        with part("Foot_"+side,ankle):
            oval("Foot",(s*15,6,4),(5,5,10),skin)
        with part("Sneaker_"+side,ankle):
            x = s*15
            for z in range(-5,18,3):
                w = 16*math.sqrt(1-((z-5)/15)**2)
                box("Tread",(x,.7,z),(w,1.5,1.9),sole,.36)
            oval("Toe panel",(x,6,15),(6.5,2.5,4.85),tan)
            for j in (-1,1):
                cord("Side piping",[(x+j*7.4,6,-2),(x+j*8.1,9,3),(x+j*7.5,6,11)],.59,stitch)
                for i in range(3):
                    oval("Eyelet",(x+j*4,10+i*1.6,12.5-i*2),(.85,.85,.48),brass)
            box("Heel tab",(x,14,-8),(3.1,6,1.2),tee,.45)
            form(sole,[(0,x,8,14,5),(2,x,8.6,15,5)])
            form(tee,[(1,x,8.6,15,5),(4,x,8.7,15,5),(5,x,8,14,5)])
            form(leather,[(4,x,8.4,14.7,5),(8,x,8,14,5),(10,x,7.5,11,2),(15,x,7,8,0)])
            form(tan,[(13,x,7.4,8.6,0),(16,x,7.2,8,0)])
            for i in range(3):
                cord("Lace",[(x+j,10+i*1.6,14-i*2-abs(j)*.35) for j in (-4,0,4)],.57,tee)
    with part("Satchel",chest):
        for x in (8,22):
            oval("Rivet",(x,102+(x-15)*.12,23.65),(.72,.72,.34),brass)
        box("Front pouch",(15,94.6,22.8),(17,7,2.5),tan,1,.12)
        box("Zip",(15,95.6,24.12),(15,.7,.4),welt,.17,.12)
        box("Pull",(10,94,24.6),(1.25,3.4,.6),brass,.27,-.25)
        for j in range(-7,8):
            box("Stitch",(15+j,98.7+j*.12,23.58),(.64,.19,.18),thread,.06,.12)
        box("Keeper",(15,98,24.58),(1.65,3.9,.38),leather,.16,.12)
        oval("Stud",(15,97,24.9),(.46,.46,.22),brass)
        path = [(-14,133,14),(-6,120,16.6),(9,101,19),(19,99,12),(22,101,0),
                (14,105,-13),(-10,130,-12),(-14,135.6,0),(-14,133,14)]
        for i in range(-2,3):
            cord("Strap",[(x+i*.76,y+i*.5,z) for x,y,z in path],.75,leather)
        box("Bag",(15,98,18),(20,17,9),leather,2,.12)
        box("Flap",(15,102,22),(20,9,3),tan,1,.12)
        box("Clasp",(15,98,24),(3,5,1),brass,.4,.12)
        box("Buckle",(-6,120,17.6),(6,4,1),brass,.45,.56)
        box("Webbing",(-6,120,18.2),(4,2,1),leather,.25,.56)


def socket(name, pivot):
    obj = bpy.data.objects.new(name, None)
    bpy.context.collection.objects.link(obj)
    obj.location = tuple(value * .01 for value in point(*pivot))
    return obj

bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete()
outfit()
portrait(False)
portrait(True)
with part("FacialHair_Goatee", head):
    for s in (-1,1):
        cord("Moustache",[(s*.7,152,13.2),(s*3,151.8,12.9),(s*5,150.5,12)],.8,hair)
    strand(hair,[(142,0,.1,.1,10),(145,0,5,3,10),(148,0,4,1.3,12)])

# Unit scale equips an option. Zero scale keeps alternatives in one portable GLB.
for name in ("Head_Female", "Eyes_Female", "Brows_Female", "Hair_Ponytail", "FacialHair_Goatee"):
    bpy.data.objects[name].scale = (0, 0, 0)

socket("Slot_Headgear", (0, 176, 0))
socket("Slot_Wings", (0, 124, -17))
for side, x in (("L", 35), ("R", -35)):
    socket("Slot_Hand_"+side, (x, 73, 2))

bpy.ops.export_scene.gltf(filepath=str(output / "supplier.glb"), export_format="GLB",
                          export_texcoords=False, export_yup=True)
