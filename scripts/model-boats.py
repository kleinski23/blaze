"""Build the A-series at game scale. The origin is the standing spot, +Z the bow."""
import math
import runpy
import sys
from pathlib import Path

import bpy

scripts = Path(__file__).resolve().parent
buildings = runpy.run_path(str(scripts / "model-buildings.py"))
thumbnail = runpy.run_path(str(scripts / "thumbnail.py"))["thumbnail"]
P, Kit, material = (buildings[key] for key in ("P", "Kit", "material"))
paints = ("C78342", "227E80", "777342", "F0DBAB", "75402A", "A2382E", "A05B2B", "233E62", "546949")


def hull(k, number, paint):
    width = (0.74, 0.61, 0.79, 0.78, 0.71, 0.81, 0.68, 0.75, 0.82)[number-1]
    stern = 0.12 if number in (2, 5, 7) else 0.56
    stations = [(-1.62, stern, .65), (-1.28, .81, .53), (-.76, .96, .47),
                (0, 1, .44), (.68, .93, .49), (1.2, .67, .58), (1.57, .33, .71), (1.83, .055, .89)]
    trim = material("Boat trim", "B5523C" if number == 1 else "CE9354")
    ends = {stations[0]: [], stations[-1]: []}
    for side in (-1, 1):
        def section(station, t, inset=0):
            z, beam, rim = station
            radius = width * beam * (.22 + .78 * math.sqrt(t))
            return P(side * max(.006, radius-inset), -.46 + (rim+.46)*t, z)

        for station, rows in ends.items():
            rows.append([section(station, i/6) for i in range(7)])
        for a, b in zip(stations, stations[1:]):
            k.c.face([section(a, 0), section(b, 0), P(0,-.49,b[0]), P(0,-.49,a[0])][::side], k.timber[0])
            for i in range(6):
                low, high = i/6, (i+1)/6
                def panel(s):
                    return [section(s, low), section(s, high, -.014),
                            section(s, high, .068), section(s, low, .068)]
                left, right = panel(a), panel(b)
                faces = [[left[j-1], left[j], right[j], right[j-1]] for j in range(4)]
                k.solid(faces, paint if i else k.timber[1])
                if i in (3, 4, 5):
                    # Recessed seams follow the sweep of each strake.
                    k.rod(tuple_point(section(a, low, -.013)), tuple_point(section(b, low, -.013)),
                          .006, k.timber[1], 5)
                    pin = section(a, low+.075, -.014)
                    k.blob(tuple_point(pin), (.014,.018,.018), k.brass, 1, 0)
            if a[0] > -1.6 and a[0] < 1.5:
                k.rod(tuple_point(section(a, .43, .085)), tuple_point(section(a, .98, .085)),
                      .033, k.timber)
        k.path([(side*w*width, y, z) for z,w,y in stations], [.06]*len(stations), trim, 8)
        k.path([tuple_point(section(s, .84, -.012)) for s in stations], [.018]*len(stations),
               k.cream if number in (2, 3, 6, 9) else k.brass)
        # Woven fenders hang outside the rub rail, clear of the rowing seat.
        for z, beam, rim in stations[2:5:2]:
            x = side * (width * beam + .085)
            k.rod((x - side*.16, rim-.08, z), (x, rim+.075, z), .018, k.timber[2])
            k.rod((x, rim+.075, z), (x, rim-.16, z), .018, k.timber[2])
            k.lathe((x, rim-.43, z), [(0,.035), (.05,.085), (.19,.095), (.26,.055),
                                     (.28,.03)], k.cream, 10)
            for drop in (.24, .35):
                k.lathe((x, rim-drop, z), [(0,.098), (.034,.098)], trim, 10)
        for z in (-.76, .68):
            for offset in (-.04, 0, .04):
                k.rod((side*width*.95, .42, z+offset), (side*width*.95, .55, z+offset), .023, k.brass)
    for station in (stations[0], stations[-1]):
        z,w,y = station
        left, right = ends[station]
        for i in range(6):
            panel = [left[i], right[i], right[i+1], left[i+1]]
            k.c.face(panel, paint)
            k.c.face([v + P(0,0,.012 if z < 0 else -.012) for v in panel[::-1]], k.timber[0])
        k.block((0, y, z), (2*w*width+.07, .10, .11), trim)
    k.rod((0,-.43,1.78), (0,1.00,1.89), .083, k.timber, 8)
    k.rod((0,.92,1.88), (0,1.02,1.89), .092, k.brass)
    if number in (2, 4, 8, 9):
        for side in (-1,1):
            for j in range(6):
                a = j*math.tau/6
                y, z = .22+.067*math.cos(a), .36+.083*math.sin(a)
                x = width*(.98-.11*z+.43*(y-.22))
                k.blob((side*x,y,z),(.024,.037,.045),k.cream if number == 2 else k.red[2] if number == 4 else k.brass,1)
            k.blob((side*width*.94,.22,.36),(.034,.048,.048),k.brass,1)
    for j in range(-6, 7):
        beam = (1-abs(j/7)**2.4)*width*.68
        k.block((0,-.04,j*.212), (beam*2,.08,.207), k.plank, .01)
    for z in (-.86, .86):
        k.block((0,.28,z), (width*1.51,.085,.31), k.plank)
        for x in (-.29,.29):
            k.block((x,.13,z), (.07,.26,.21), k.timber)
    # A clear thwart amidships, between the cabin/cargo and the mast.
    for z in (-.24,-.06,.12):
        k.block((0,.285,z), (width*1.56,.075,.175), k.plank, .012)
    for x in (-.32,.32):
        k.block((x,.13,-.06), (.08,.26,.47), k.timber)
    k.block((-.12,.35,-.06), (.58,.085,.46), k.teal[1], .04)
    for x in (-.35,.11):
        k.block((x,.393,-.06), (.027,.01,.4), k.cream, .004)
    k.block((0,-.42,.02), (.17,.13,3.28), k.timber)
    return width


def tuple_point(v):
    return (v.x, v.z, -v.y)


def sail(k, z, height, reach, striped=False):
    # Twice the luff and 1.5 times the foot give three times the canvas area.
    rise, reach = 2*(height-.93), 1.5*reach
    foot = 1.04
    top = foot + rise + .28
    swing = .58 if z > 0 else 0
    k.rod((0,0,z), (0,top,z), .079, k.timber, end=.04)
    k.blob((0,top,z), (.087,)*3, k.brass, 2, 0)

    def point(t, h):
        run = t*reach*(1-.43*h)
        belly = math.sin(math.pi*t)*(.12+.16*math.sin(math.pi*h))
        fold = .018*math.sin(12*math.pi*t)*math.sin(math.pi*h)
        return P(swing*run + belly + fold, foot+.22*t+rise*h, z-.045-run)

    first = len(k.c.faces)
    for h in (0,1):
        y = foot + rise*h
        k.rod((0,y,z+.11), tuple_point(point(1.035,h)), .043, k.plank)
        for dy in (-.065,0,.065):
            k.rod((0,y+dy-.025,z),(0,y+dy+.025,z),.089,k.brass,10)
    for i in range(24):
        cloth = k.cream if striped and (i//4)%2 else k.canvas
        for j in range(10):
            quad = [point(t/24,h/10) for t,h in [(i,j),(i+1,j),(i+1,j+1),(i,j+1)]]
            k.c.face(quad,cloth)
    for i in range(7):
        seam = [tuple_point(point(i/6,j/10)) for j in range(11)]
        k.path(seam,[.011 if i in (0,6) else .006]*11,k.plank[2],5)
    k.rod((0,top-.08,z),tuple_point(point(1,0)),.012,k.plank)
    k.rigs.append(("Yard", first, len(k.c.faces), P(0,foot,z)))
    k.rod((0,top-.08,z),(0,.84,1.79 if z > 0 else -1.54),.012,k.plank)
    k.rigs.append(("Pennant", len(k.c.faces), len(k.c.faces)+1, P(0,top,z)))
    k.c.face([P(0,top-.02,z),P(0,top-.24,z),P(0,top-.12,z-.62)], k.red[1])


def canopy(k, width, woven):
    for side in (-1,1):
        for z in (-1.22,-.47):
            k.rod((side*width*.8,.34,z),(side*width*.8,1.48,z),.035,k.timber)
    for i in range(8):
        def arch(j):
            angle = math.pi*j/8
            return (width*.96*math.cos(angle),1.38+(.51 if woven else .24)*math.sin(angle))
        a,b = arch(i),arch(i+1)
        for j in range(5):
            z = -1.47+j*.24
            face = [P(*a,z),P(*b,z),P(*b,z+.24),P(*a,z+.24)]
            mat = k.plank[(i+j)%3] if woven else k.red[2]
            k.c.face(face,mat)

        for z in (-1.47,-.27):
            k.rod((*a,z),(*b,z),.025,k.brass if woven else k.cream)
        if woven:
            k.rod((*a,-1.47),(*a,-.27),.021,k.timber)
        else:
            k.blob((a[0],a[1]-.04,-.27),(.115,.11,.032), k.red[2],2)
    k.block((0,.41,-.88),(.85,.16,.36),k.red)
    for x in (-.32,-.16,0,.16,.32):
        k.block((x,.42,-.88),(.06,.17,.37),k.cream)


def outfit(k, n, w):
    if n in (1,7):
        for side in (-1,1):
            x = side*(w+.07)
            k.rod((x,.58,-.84),(x,.04,.88),.034,k.timber)
            k.block((x,.014,.98),(.072,.18,.55),k.plank,.032,pitch=-.29)
            k.block((x,.43,-.43),(.12,.12,.10),k.brass)
    if n in (2,5,8):
        k.canvas = material("Boat sail", {2:"C4644A",5:"E4A242",8:"F3E6C4"}[n])
        sail(k,.67,2.66,1.25 if n == 8 else 1.83,n == 2)
        if n == 8:
            sail(k,-.78,1.91,.69)
    if n == 2:
        for side in (-1,1):
            x = side*1.22
            k.path([(x,.03,-1.39),(x,-.14,-1.11),(x,-.14,1.08),(x,.06,1.36)],
                   [.043,.083,.083,.043],k.plank)
            for z in (-.76,.68):
                k.path([(side*.43,.52,z),(side*.84,.51,z),(x,.17,z),(x,-.14,z)],
                       [.05]*4,k.plank)
                k.rod((x,-.14,z-.065),(x,-.14,z+.065),.094,k.timber)
    if n == 3:
        for x in (-.27,.27):
            k.lathe((x,.32,-.88),[(0,.23),(.29,.20),(.42,.115)],k.timber)
            for i in range(10):
                a = math.tau*i/10
                k.rod((x+.24*math.cos(a),.34,-.88+.24*math.sin(a)),
                      (x+.12*math.cos(a),.75,-.88+.12*math.sin(a)),.017,k.plank)
            for y,r in ((.37,.24),(.57,.22),(.74,.13)):
                k.rod((x,y,-.88),(x,y+.03,-.88),r,k.plank,12)
        for z in (.35,.59):
            k.rod((w,.5,z),(w+.13,.11,z),.022,k.timber)
            k.blob((w+.13,.13,z),(.13,.17,.13),k.brass)
    if n in (4,7):
        canopy(k,w,n == 7)
    if n == 6:
        k.block((0,.81,-.95),(.98,1.16,.97),k.cream)
        k.block((0,1.46,-.95),(1.17,.15,1.14),k.red)
        for side in (-1,1):
            for t in (-.21,.21):
                k.block((t,1.08,-.95+side*.49),(.34,.4,.045),k.teal)
                k.block((side*.49,1.08,-.95+t),(.045,.4,.34),k.teal)
            k.block((side*.49,.92,-.47),(.075,.95,.075),k.timber)
            for i in range(12):
                def ring(j):
                    return (side*.55,.67+.18*math.sin(j*math.pi/6),-.95+.18*math.cos(j*math.pi/6))
                k.rod(ring(i),ring(i+1),.046,k.cream if i%3 == 0 else k.red[1])
        k.lathe((0,1.53,-1.16),[(0,.10),(.26,.10),(.29,.16),(.34,.03)],k.iron)
    if n == 9:
        for z in (-.86,.86):
            k.block((0,.48,z),(.78,.30,.44),k.timber)
            for y in (.43,.57):
                k.block((0,y,z),(.82,.10,.46),k.plank)
            for i in range(12):
                k.blob(((i%4-1.5)*.176,.66+k.rng.random()*.06,z+(i//4-1)*.14),
                       (.092,)*3,k.red if z>0 else k.leaf,2)
        k.path([(0,0,-1.36),(0,1.32,-1.36),(0,1.49,-1.17),(0,1.49,-.80)],
               [.053]*4,k.timber)
        k.lantern(0,1.29,-.80)


def finish(obj, k):
    """Project grain along the hull strakes, with a finer weave on the sail."""
    boards = k.plank + k.timber + [bpy.data.materials["Hull"], bpy.data.materials["Boat trim"]]
    if hasattr(k, "canvas"):
        boards.append(k.canvas)
    buildings["relief"](obj, boards)
    uv = obj.data.uv_layers.active
    for face in obj.data.polygons:
        mat = obj.data.materials[face.material_index]
        for loop in face.loop_indices:
            v = obj.data.vertices[obj.data.loops[loop].vertex_index].co
            if mat.name in ("Hull", "Boat trim"):
                uv.data[loop].uv = (v.z*1.8 + .025*math.sin(4*v.y), (v.y+v.x)*.43)
            elif mat.name == "Boat sail":
                uv.data[loop].uv = (v.y*3, v.z*3)


def ornament(k, name):
    honey = buildings["glow"]("Honey light", "FFB449", 3.0)
    if name == "lantern":
        k.path([(0,.95,1.89),(0,1.43,1.89),(0,1.52,1.99),(0,1.52,2.20)],
               [.04]*4,k.timber)
        k.rod((0,1.52,2.15),(0,1.39,2.15),.016,k.brass)
        k.lathe((0,1.1,2.15),[(0,.09),(.05,.13),(.23,.12),(.27,.14),(.32,.04)],
                [k.brass,honey,k.brass,k.iron],8)
    elif name == "flowers":
        for i in range(7):
            x = (i-3)*.092
            y = 1.11-.19*abs(i-3)/3
            k.rod((0,.86,1.83),(x,y,1.91),.016,k.leaf)
            k.blob((x,y-.07,1.94),(.09,.12,.065),k.leaf,1)
            for j in range(5):
                a = j*math.tau/5
                k.blob((x+.054*math.sin(a),y+.054*math.cos(a),2.0),
                       (.049,.05,.035),k.bloom[i%3],1)
            k.blob((x,y,2.04),(.036,)*3,k.brass,1)
    else:
        for side in (-1,1):
            x = side*.66
            k.rod((0,.54,.86),(x,.65,.86),.026,k.timber)
            k.rod((x,.62,.86),(x,1.53,.86),.03,k.timber)
            k.blob((x,1.53,.86),(.053,)*3,k.brass,1)
            points = [(x*(1-i/8),1.48-.4*i/8-.22*math.sin(math.pi*i/8),.86+i/8)
                      for i in range(9)]
            k.path(points,[.012]*9,k.timber,5)
            for i in (1,3,5,7):
                u,y,z = points[i]
                if name == "lights":
                    k.blob((u,y-.047,z),(.053,.068,.053),honey,2,0)
                else:
                    k.c.face([P(*points[i-1]),P(*points[i]),P(u,y-.19,z)],
                             [k.red[2],k.cream,k.teal[0],k.brass][i//2])
        k.rod((0,.96,1.86),(0,1.10,1.86),.025,k.brass)


def rig_sails(obj, rigs):
    # Split from the end so the remaining face indices stay valid.
    for label, first, end, pivot in reversed(rigs):
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="DESELECT")
        bpy.ops.object.mode_set(mode="OBJECT")
        for i in range(first, end):
            obj.data.polygons[i].select = True
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.separate(type="SELECTED")
        bpy.ops.object.mode_set(mode="OBJECT")
        part = next(o for o in bpy.context.selected_objects if o != obj)
        part.name = label
        part.location = pivot
        for v in part.data.vertices:
            v.co -= pivot


wanted = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
for n, color in enumerate(paints,1):
    name = f"boat-a{n}"
    if wanted and name not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(n+80)
    kit.rigs = []
    width = hull(kit,n,material("Hull",color))
    outfit(kit,n,width)
    kit.c.build(name)
    bpy.context.view_layer.objects.active = bpy.data.objects[name]
    finish(bpy.data.objects[name], kit)
    rig_sails(bpy.data.objects[name], kit.rigs)
    bpy.ops.export_scene.gltf(filepath=str((scripts.parent / "assets/farm/upgrades") / (name+".glb")),export_format="GLB")
    if kit.rigs:
        bpy.ops.object.select_all(action="SELECT")
        bpy.ops.object.join()
    thumbnail((scripts.parent / "web/workspace/concepts/upgrades") / (name+".png"))

for name in ("lantern", "flowers", "lights", "flags"):
    if wanted and name not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(105)
    ornament(kit, name)
    kit.c.build(name)
    bpy.ops.export_scene.gltf(filepath=str(scripts.parent / f"assets/farm/upgrades/bow-{name}.glb"),
                              export_format="GLB")
