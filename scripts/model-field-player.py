"""Fit the Orchard Farm Tripo multipart export to the shared player face slots."""
from pathlib import Path
import runpy

import bpy
import bmesh
from mathutils import Vector

root = Path(__file__).resolve().parents[1]
assets = root / "assets/farm"
bpy.ops.wm.read_factory_settings(use_empty=True)
helpers = runpy.run_path(str(root / "scripts/model-swordsman.py"))
material, loft = helpers["material"], helpers["loft"]
skin = material("Warm skin", "EEAD7C", .78)
canvas = material("Pine canvas", "405D55", .91)
roll = material("Rolled canvas", "597568", .93)
brass = material("Antique brass", "D5A15E", .46, .52)
linen = material("Oat cotton", "F5DFB9", .91)
denim = material("Indigo", "394454", .93)
coffee = material("Coffee twill", "58413A", .94)
leather = material("Saddle", "925333", .73)
sole = material("Rubber", "3A2D27", .86)
hair = material("Chestnut", "593123", .65)
unit = .00185
head = (0, 16, 798)


def scene(path):
    bpy.ops.import_scene.gltf(filepath=str(path))
    return list(bpy.context.selected_objects)


def finish(obj, name, pivot, mat=None, hidden=False):
    obj.name = obj.data.name = name
    if mat:
        obj.data.materials.clear()
        obj.data.materials.append(mat)
    for face in obj.data.polygons:
        face.use_smooth = True
    obj.location = Vector(pivot)*unit
    obj.scale = (0,)*3 if hidden else (1,)*3
    obj.rotation_mode = 'XYZ'
    obj.rotation_euler = (0,0,0)
    obj.data.update()


def shape(name, mat, rings, hidden=False):
    # Rings are height, lateral centre, width radius, depth radius and rear offset.
    obj = loft(name, [(z,w,d,-y) for z,x,w,d,y in rings], mat, 32)
    pivot = Vector((rings[-1][1],rings[-1][4],rings[-1][0]))
    for v in obj.data.vertices:
        v.co.x += rings[v.index//32][1]
        v.co = (v.co-pivot)*unit
    finish(obj,name,pivot,hidden=hidden)
    return obj


def accent(obj, mat, test):
    obj.data.materials.append(mat)
    index = len(obj.data.materials)-1
    for f in obj.data.polygons:
        if test(*f.center):
            f.material_index = index


def crop_hair(obj):
    # Keep the swept locks outside the forehead. The interchangeable heads fill the opening.
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    def keep(x,y,z):
        if z > 901 or (y > 31 and z > 832):
            return True
        if z < 849:
            return False
        return (y < -47 or abs(x) > 57 or (abs(x)>37 and y < -29)
                or (z > 882 and (abs(x)>43 or y < -44)))
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not keep(*v.co)], context='VERTS')
    bm.to_mesh(obj.data)
    bm.free()


def shirt_bag(obj):
    # The original strap wraps around the thick jacket collar.
    bag = obj.copy()
    bag.data = obj.data.copy()
    bpy.context.collection.objects.link(bag)
    bag.name = bag.data.name = "Satchel_Tee"
    bm = bmesh.new()
    bm.from_mesh(bag.data)
    bmesh.ops.delete(bm,geom=[v for v in bm.verts if v.co.z>696],context='VERTS')
    bm.to_mesh(bag.data)
    bm.free()
    for v in bag.data.vertices:
        v.co.x *= .93
        v.co.y = 16 + (v.co.y-16)*.94
        v.co = (v.co-Vector((0,16,689)))*unit
    bag.scale = (0,)*3
    shape("ShoulderStrap",coffee,[(684,-16,17,7,-45),(708,-29,17,6,-39),
        (739,-47,17,7,-24),(756,-56,16,10,-4),(761,-58,16,19,18)],True)
    shape("RearStrap",coffee,[(678,-14,18,7,80),(704,-29,18,7,77),
        (738,-46,18,8,63),(755,-56,16,10,44),(761,-58,16,19,18)],True)


def imported_parts():
    parts = [
        ("Cargos",coffee,(0,12,471)), ("Hair_Swept",hair,head),
        ("Jacket",canvas,(0,16,689)), ("Sneaker_R",leather,(-86,23,95)),
        ("Sneaker_L",leather,(86,23,95)), ("Satchel",leather,(0,16,689)),
        ("Sleeve_R",canvas,(-98,27,701)), ("Sleeve_L",canvas,(98,32,701)),
        ("Hand_R",skin,(-149,2,500)), ("Hand_L",skin,(150,4,488)),
        ("Tee",linen,(0,16,689)), ("Forearm_R",skin,(-130,19,565)),
        ("Neck",skin,head), ("Forearm_L",skin,(134,21,550)),
    ]
    source = scene(root / "doc/art-reference/supplier/orchard-male-parts.glb")
    for i,(name,mat,pivot) in enumerate(parts):
        obj = bpy.data.objects[f"tripo_part_{i}"]
        matrix = obj.matrix_world.copy()
        obj.parent = None
        for v in obj.data.vertices:
            v.co = (matrix @ v.co)*1000
        if i == 1:
            crop_hair(obj)
        finish(obj,name,pivot,mat)
        if i in (3,4):
            accent(obj,linen,lambda x,y,z: z < 32 or (y < -25 and z > 55))
            accent(obj,sole,lambda x,y,z: z < 10)
        elif i in (6,7):
            accent(obj,roll,lambda x,y,z: z < (603 if i==6 else 584))
            accent(obj,linen,lambda x,y,z: z < (571 if i==6 else 553))
        elif i == 5:
            accent(obj,coffee,lambda x,y,z: z > 622)
            accent(obj,brass,lambda x,y,z: -68<x<-25 and 682<z<697 and y < -46)
            shirt_bag(obj)
        elif i == 2:
            accent(obj,brass,lambda x,y,z: y < -46 and any((x-u)**2+(z-h)**2<48
                   for u,h in [(-29,500),(-26,550),(-22,602),(-21,652)]))
        elif i == 11:
            accent(obj,linen,lambda x,y,z: z>541)
        for v in obj.data.vertices:
            v.co = (v.co-Vector(pivot))*unit
        obj.data.update()
    for obj in source:
        if obj.type == 'EMPTY':
            bpy.data.objects.remove(obj, do_unlink=True)


def fit_heads():
    for obj in scene(assets / "supplier.glb"):
        if not obj.name.startswith(("Head_", "Hair_", "Eyes_", "Brows_", "FacialHair_", "Nose", "Smile")):
            bpy.data.objects.remove(obj,do_unlink=True)
            continue
        obj.location = Vector(head)*unit
        for v in obj.data.vertices:
            v.co *= .46*1.85
        if obj.name == "Hair_Tousled":
            obj.scale = (0,)*3


def base_layers():
    shape("Body",skin,[(429,0,63,38,12),(515,0,66,43,15),(680,0,78,45,20),
                       (724,0,81,40,21),(749,0,66,33,22),(770,0,30,25,23),(805,0,23,20,18)])
    # Tripo omits fabric underneath the satchel and its diagonal strap.
    lining = shape("JacketLining",canvas,[(482,0,89,65,13),(521,0,96,70,14),
        (586,0,90,67,14),(657,0,88,64,17),(705,0,102,62,21),
        (735,0,106,56,21),(753,0,92,45,20),(770,0,54,35,22)])
    bm = bmesh.new()
    bm.from_mesh(lining.data)
    def opening(face):
        x,y,z = (lining.location + face.calc_center_median())/unit
        return len(face.verts)>4 or (y<0 and -13<x<17)
    bmesh.ops.delete(bm,geom=[f for f in bm.faces if opening(f)],context='FACES')
    bm.to_mesh(lining.data)
    bm.free()
    shape("Placket",canvas,[(628,-20,8,5,-40),(650,-21,10,6,-40),
                              (700,-25,13,6,-35),(732,-35,14,6,-27)],True)
    shape("Waist",coffee,[(355,0,66,43,11),(405,0,82,53,11),(472,0,79,51,11)])
    shape("Base_Tee",linen,[(467,0,92,65,11),(478,0,93,66,11),(493,0,89,64,13),
          (504,0,89,65,13),(535,0,81,61,15),(609,0,82,56,17),(680,0,91,57,19),
          (721,0,95,51,21),(742,0,87,46,21),(756,0,56,37,22),(770,0,32,31,22)],True)
    shape("Shorts",denim,[(378,0,88,58,11),(405,0,92,61,11),(465,0,87,58,11),(484,0,84,55,11)],True)
    for sign,side in [(-1,"R"),(1,"L")]:
        def limb(label,mat,rings,hidden=False):
            shape(label+"_"+side,mat,[(z,sign*x,w,d,y) for z,x,w,d,y in rings],hidden)
        wrist = 498 if sign < 0 else 485
        limb("Arm",skin,[(wrist-10,149,13,14,2),(wrist,149,15,15,4),
                         (531,139,19,19,14),(565,128,22,23,23),(675,104,27,29,27),
                         (705,92,26,28,24),(722,82,21,22,23)],True)
        limb("TeeSleeve",linen,[(633,115,32,34,26),(643,113,33,35,26),
             (704,96,33,38,25),(730,83,29,30,23),(744,73,19,22,21)],True)
        limb("Shorts",denim,[(300,59,48,52,14),(312,58,49,53,14),(385,46,49,58,12),
                              (421,43,47,57,12)],True)
        limb("Leg",skin,[(70,86,21,22,23),(128,81,23,26,23),(182,75,31,34,23),
                         (236,69,32,33,12),(263,67,34,35,10),(363,51,42,44,11)],True)
        limb("Sock",linen,[(48,86,22,24,23),(104,84,26,29,24),(115,83,27,30,24)])
        limb("Foot",linen,[(2,87,34,69,-9),(10,87,38,73,-9),(31,87,37,73,-9),
                           (42,87,33,65,-6),(57,86,26,39,11),(75,86,22,25,24)],True)
    for name,pivot in {"Headgear":(0,16,951),"Wings":(0,89,682),
                       "Hand_R":(-148,-6,444),"Hand_L":(148,-4,438)}.items():
        obj=bpy.data.objects.new("Slot_"+name,None)
        bpy.context.collection.objects.link(obj)
        obj.location=Vector(pivot)*unit


imported_parts()
fit_heads()
base_layers()
bpy.ops.export_scene.gltf(filepath=str(assets / 'supplier-field.glb'),export_format='GLB',
                          export_texcoords=False,export_yup=True)
