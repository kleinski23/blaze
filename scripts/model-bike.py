"""Run blender -b --factory-startup -P scripts/model-bike.py from the project root."""
import math
import runpy
from pathlib import Path

import bpy
from mathutils import Matrix

base = runpy.run_path(str(Path(__file__).with_name("model-buildings.py")))
bpy.ops.wm.read_factory_settings(use_empty=True)
paint, rubber, rim, leather, brass = [
    [base["material"](name, color, 0.52)]
    for name, color in (("Bike enamel", "C54639"), ("Tyre", "302E32"), ("Ivory", "FFE5B2"),
                        ("Saddle", "713D29"), ("Brass", "DC993F"))
]


def ring(z, radius, width, mat, start=0, count=32):
    points = [(0, 0.3 + radius * math.cos(i * math.tau / 32),
               z + radius * math.sin(i * math.tau / 32)) for i in range(start, start + count + 1)]
    k.path(points, [width] * len(points), mat, 8)


def tube(points, width, mat):
    k.path(points, [width] * len(points), mat, 8)


def basket(woven):
    # Tapered hoops leave the top and the gaps between the stays open.
    mat = cane if woven else chrome
    for i in range(7 if woven else 4):
        t = i / (6 if woven else 3)
        x, y, d = 0.155 + t * 0.048, 0.72 + t * 0.22, 0.116 + t * 0.025
        hoop = [(a*x, y, 0.69+b*d) for a,b in
                [(1,.65),(.7,1),(-.7,1),(-1,.65),(-1,-.65),(-.7,-1),(.7,-1),(1,-.65),(1,.65)]]
        tube(hoop, 0.013 if t == 1 else 0.011 if woven else 0.005, mat)
    for i in range(-3, 4):
        a = i / 5
        tube([(a*.203,.94,.549),(a*.155,.72,.574),(a*.155,.72,.806),(a*.203,.94,.831)],
             .007, leather if woven else chrome)
        for side in (-1, 1):
            k.rod((side*.155,.72,.69+a*.116),(side*.203,.94,.69+a*.141),.006, mat)
    for side in (-.09,.09):
        k.rod((side,.72,.78),(side,.65,.49),.012,chrome)
    if woven:
        k.block((0,.852,.838),(.096,.063,.015),leather,.006)
        k.rod((0,.852,.84),(0,.852,.855),.014,brass)


def moving_part(label, at):
    k.c.build(label)
    piece = bpy.data.objects[label]
    piece.location = base["P"](*at)
    moving.append(piece)


def drivetrain(style):
    global k
    beach = style == "cruiser"
    city = style == "mamachari"
    for label, z in zip(("Back", "Front"), wheel_positions(style)):
        k = base["Kit"](23)
        position = (0, .3, z)
        z = 0
        hub = (0, 0.3, z)
        ring(z, 0.26 if beach else 0.268, 0.04 if beach else 0.032, rubber)
        ring(z, 0.225 if beach else 0.233, 0.019 if beach else 0.015, chrome if city else rim)
        k.rod((-0.07, 0.3, z), (0.07, 0.3, z), 0.042, brass)
        for i in range(10):
            angle = i * math.tau / 10
            k.rod(hub, (0, 0.3 + 0.23 * math.cos(angle),
                        z + 0.23 * math.sin(angle)), 0.008, rim, 5)
        moving_part("BikeWheel" + label, position)
        wheel = moving[-1].data
        wheel.transform(Matrix.Translation(base["P"](0, -.3, 0)))
        height = [v.co.z for v in wheel.vertices]
        assert abs(max(height) + min(height)) < .001, f"{style} {label} wheel is off axis"

    k = base["Kit"](23)
    for side in (-1, 1):
        x = side * .128
        k.rod((0, 0, 0), (x, 0, 0), .017, chrome)
        k.rod((x, 0, 0), (x, 0, side * .115), .018, chrome)
        k.rod((x, 0, side * .115), (side * .177, 0, side * .115), .012, brass)
    moving_part("BikeCrank", (0, .29, .13))
    for side, label in ((1, "Left"), (-1, "Right")):
        k = base["Kit"](23)
        k.block((0, 0, 0), (.105, .026, .085), rubber, .006)
        k.block((side * .053, 0, 0), (.006, .015, .055), brass, .002)
        moving_part("BikePedal" + label, (side * .18, .29, .13 + side * .115))


def wheel_positions(style):
    return (-.49, .68) if style == "cruiser" else (-.39, .61)


def frame(style):
    beach = style == "cruiser"
    city = style == "mamachari"
    rear, front = wheel_positions(style)
    for z in (rear, front):
        ring(z, 0.32, 0.028, chrome if city else paint, -9 if z < 0 else -5, 14 if z < 0 else 10)
        for side in (-0.055, 0.055):
            axle = (side, 0.3, z)
            k.rod(axle, (side, 0.72, 0 if z < 0 else 0.48), 0.019, paint)
            if z < 0:
                k.rod(axle, (side, 0.29, 0.13), 0.019, paint)

    crank = (0, 0.29, 0.13)
    k.rod(crank, (0, 0.81, -0.025), 0.032, paint)
    if beach:
        tube([crank,(0,.32,.26),(0,.39,.37),(0,.56,.43),(0,.7,.48)],.038,paint)
        tube([(0,.4,rear+.08),(0,.57,-.18),(0,.665,.02),(0,.72,.23),(0,.725,.36),(0,.7,.48)],.032,paint)
        tube([(0,.61,.03),(0,.6,.23),(0,.64,.39),(0,.7,.48)],.018,rim)
    elif city:
        for rise in (0,.095):
            tube([(0,.31+rise,.12),(0,.33+rise,.26),(0,.39+rise,.34),(0,.61+rise,.48)],.022,paint)
        k.block((-.064,.51,rear+.035),(.025,.19,.32),paint,.012)
    else:
        k.rod(crank, (0, 0.7, 0.48), 0.037, paint)
        k.rod((0, 0.68, 0.01), (0, 0.74, 0.48), 0.023, rim)
    k.rod((0, 0.65, 0.5), (0, 0.885, 0.41), 0.033, paint)
    for side in (-1,1):
        x = side*.24
        tube([(0,.885,.41),(x*.55,.92 if beach else .885,.45),(x,.885,.41)],.018,chrome)
        tube([(x,.89,.39),(x*.86,.82,.48),(x*.5,.69,.45),(x*.25,.51,front-.06)],.006,rubber)
        k.rod((x,.89,.39),(x*1.12,.86,.315),.008,chrome)
        k.rod((side*.08,.296,rear),(side*.08,.676,rear-.095),.012,chrome)
        k.rod((side*.067,.737,-.044),(side*.067,.8,-.044),.025,brass)
    k.blob((.155,.94,.425),(.039,.029,.039),brass,1,0)
    k.rod((0,.74,.455),(0,.765,.45),.044,brass)
    k.rod((0,.765,.45),(0,.78,.445),.043,rim)
    for x in (-0.24, 0.24):
        k.rod((x, 0.885, 0.41), (x, 0.885, 0.29), 0.024, leather)
    k.block((0, 0.815, 0), (0.21, 0.07, 0.24), leather)
    for x in (-.078,0,.078):
        k.block((x,.68,rear),(.058,.033,.37),chrome if city else cane,.008)
    k.block((0,.653,rear-.188),(.11,.066,.042),leather,.01)
    k.block((0,.655,rear-.21),(.077,.045,.02),red,.008)
    for y in (.236,.352):
        k.rod((-.081,y,rear),(-.081,y,.13),.011,rubber)
    k.block((-.09,.35,(rear+.13)/2),(.035,.063,.13-rear),paint,.012)
    k.rod((-.09,.29,.13),(-.11,.29,.13),.069,rim,16)
    k.rod((-.11,.29,.13),(-.12,.29,.13),.031,chrome,12)
    k.rod((-0.075, 0.29, 0.13), (0.075, 0.29, 0.13), 0.088, brass, 16)
    k.rod((0, 0.689, 0.51), (0, 0.689, 0.61), 0.046, brass, 12)
    k.rod((0, 0.689, 0.61), (0, 0.689, 0.62), 0.041, rim, 12)

chrome = [base["material"]("Nickel", "ADBABC", .34)]
cane = [base["material"]("Honey cane", "D79750", .78)]
red = [base["material"]("Tail reflector", "CE3026", .32)]

for name in ("bike", "cruiser", "mamachari", "wicker", "wire"):
    moving = []
    k = base["Kit"](23)
    if name in ("wicker", "wire"):
        basket(name == "wicker")
    else:
        frame(name)
    k.c.build(name)
    if name not in ("wicker", "wire"):
        drivetrain(name)
    bpy.ops.object.select_all(action="DESELECT")
    bpy.data.objects[name].select_set(True)
    for part in moving:
        part.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(base["assets"] / (name + ".glb")),
                              use_selection=True, export_format="GLB")
    # The next frame uses the same node names for its own drivetrain.
    for part in moving:
        bpy.data.objects.remove(part, do_unlink=True)
