"""Build the A-series at game scale. The origin is the standing spot, +Z the bow."""
import math
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Vector, geometry

scripts = Path(__file__).resolve().parent
buildings = runpy.run_path(str(scripts / "model-buildings.py"))
texture = runpy.run_path(str(scripts / "town-finish.py"))["texture"]
thumbnail = runpy.run_path(str(scripts / "thumbnail.py"))["thumbnail"]
P, Kit, material = (buildings[key] for key in ("P", "Kit", "material"))
paints = ("C78342", "227E80", "777342", "F0DBAB", "75402A", "A2382E", "A05B2B", "233E62", "546949")


def binding(k, a, b, radius, mat, turns=3):
    a, b = Vector(a), Vector(b)
    for i in range(turns):
        k.rod(a.lerp(b, i/turns), a.lerp(b, (i+.88)/turns), radius, mat, 8)


def crest(k, n, side, section, stations):
    """Lay the painted badge over the two strakes between the fenders."""
    def point(z, y):
        a, b = (stations[2], stations[3]) if z < 0 else (stations[3], stations[4])
        t = .65 + y
        return section(a,t,-.027).lerp(section(b,t,-.027), (z-a[0])/(b[0]-a[0]))

    def patch(points, mat):
        k.c.face([point(x,y) for x,y in points][::side], mat)

    gold = k.red[1] if n == 4 else k.cream if n in (1,2,3,6) else k.brass
    for d in (-1,1):
        patch([(d*.22,0),(d*.34,.038),(d*.53,.032),(d*.32,-.017)], gold)
        patch([(d*.26,-.04),(d*.42,-.035),(d*.33,-.076)], gold)
    if n in (2,4):
        for i in range(5):
            a = math.tau*i/5
            patch([(r*math.sin(a+t), r*.84*math.cos(a+t))
                   for t,r in ((0,.02),(-.52,.13),(-.26,.19),(.26,.19),(.52,.13))], gold)
        k.blob(tuple_point(point(0,0)), (.023,.041,.043), k.brass, 1, 0)
    elif n in (5,7,8):
        for i in range(8):
            a = math.tau*i/8
            patch([(r*math.sin(a+t),r*.82*math.cos(a+t))
                   for t,r in ((0,.014),(-.42,.058),(0,.19 if i%2 == 0 else .12),(.42,.058))],
                  gold if i%2 == 0 else k.cream)
    else:
        patch([(-.12,0),(-.022,.084),(.09,.078),(.18,.01),(.098,-.058),(-.02,-.071)],gold)
        patch([(-.09,0),(-.2,.083),(-.19,-.078)],gold)
        patch([(-.06,.069),(-.09,.117),(.038,.081)],gold)
        k.blob(tuple_point(point(.10,.02)), (.021,.021,.021), k.iron, 1, 0)


def hull(k, number, paint):
    width = (0.74, 0.61, 0.79, 0.78, 0.71, 0.81, 0.68, 0.75, 0.82)[number-1]
    stern = 0.12 if number in (2, 5, 7) else 0.56
    stations = [(-1.62, stern, .65), (-1.28, .81, .53), (-.76, .96, .47),
                (0, 1, .44), (.68, .93, .49), (1.2, .67, .58), (1.57, .33, .71), (1.83, .055, .89)]
    trim = material("Boat trim", ("B5523C", "DBA35F", "DCAC61", "B95941", "C78846",
                                  "EDCD8C", "A85429", "D5A353", "DCA667")[number-1], .78)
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
                outer, lip, inner = [[left[j], left[j+1], right[j+1], right[j]] for j in range(3)]
                k.c.face(outer[::side], paint if i else k.timber[1])
                k.c.face(lip[::side], k.timber[0])
                k.c.face(inner[::side], k.plank[(i+1)%3])
                if i in (3, 4, 5):
                    # Recessed seams follow the sweep of each strake.
                    k.rod(tuple_point(section(a, low, -.013)), tuple_point(section(b, low, -.013)),
                          .006, k.timber[1], 5)
                    pin = section(a, low+.075, -.012)
                    k.blob(tuple_point(pin), (.016,.017,.017), k.brass, 1, 0)
            if a[0] > -1.6 and a[0] < 1.5:
                k.rod(tuple_point(section(a, .43, .085)), tuple_point(section(a, .98, .085)),
                      .033, k.timber)
        crest(k, number, side, section, stations)
        k.path([(side*w*width, y, z) for z,w,y in stations], [.065]*len(stations), trim, 8)
        k.path([tuple_point(section(s, .84, -.016)) for s in stations], [.023]*len(stations),
               k.cream if number in (2, 3, 6, 9) else k.brass)
        k.path([tuple_point(section(s, .39, -.011)) for s in stations], [.022]*len(stations),
               trim, 6)
        # Woven fenders hang outside the rub rail, clear of the rowing seat.
        for z, beam, rim in stations[2:5:2]:
            rail = side * width * beam
            x = rail + side*.105
            binding(k,(rail,rim,z-.061),(rail,rim,z+.061),.078,k.rope)
            k.path([(rail,rim+.064,z),(x,rim+.026,z),(x,rim-.16,z)], [.019]*3,k.rope)
            k.lathe((x, rim-.43, z), [(0,.035), (.05,.085), (.19,.095), (.26,.055),
                                     (.28,.03)], k.cream, 10)
            for drop in (.24, .35):
                k.lathe((x, rim-drop, z), [(0,.098), (.034,.098)], trim, 10)
        for z,beam,rim in (stations[1],stations[5]):
            x = side*width*beam
            k.block((x,rim+.065,z),(.09,.078,.10), k.brass,.014)
            k.rod((x,rim+.114,z-.113),(x,rim+.114,z+.113),.029,k.brass)
    for station in (stations[0], stations[-1]):
        z,w,y = station
        left, right = ends[station]
        for i in range(6):
            panel = [left[i], right[i], right[i+1], left[i+1]]
            k.c.face(panel[::1 if z > 0 else -1], paint)
            k.c.face([v + P(0,0,.012 if z < 0 else -.012)
                      for v in panel[::1 if z < 0 else -1]], k.timber[0])
        k.block((0, y, z), (2*w*width+.07, .10, .11), trim)
    k.path([(0,-.43,1.78),(0,.38,1.83),(0,1,1.89)], [.065,.082,.093],trim,8)
    k.rod((0,.92,1.88), (0,1.02,1.89), .101, k.brass,8)
    binding(k,(0,.745,1.864),(0,.865,1.877),.096,k.rope)
    for j in range(-6, 7):
        beam = (1-abs(j/7)**2.4)*width*.68
        k.block((0,-.04,j*.212), (beam*2,.08,.207), k.plank, .01)
    for z in (-.86, .86):
        k.block((0,.28,z), (width*1.40,.085,.31), k.plank)
        for x in (-.29,.29):
            k.block((x,.13,z), (.07,.26,.21), k.timber)
    # A clear thwart amidships, between the cabin/cargo and the mast.
    for z in (-.24,-.06,.12):
        k.block((0,.285,z), (width*1.56,.075,.175), k.plank, .012)
    for x in (-.32,.32):
        k.block((x,.13,-.06), (.08,.26,.47), k.timber)
    k.block((-.12,.35,-.06), (.58,.085,.46), k.seat, .04)
    for x in (-.35,.11):
        k.block((x,.393,-.06), (.027,.01,.4), k.cream, .004)
    # A fitted foredeck keeps the anchor line ahead of the casting platform.
    for j in range(5):
        z = 1.06+j*.122
        beam = (.73 - .097*j)*width-.05
        k.block((0,.495,z), (beam*2,.065,.119), k.plank[j%3],.009)
    k.lathe((0,.525,1.5),[(0,.075),(.12,.059),(.132,.085),(.17,.081)],k.brass,8)
    coil = [(math.sin(i*.49)*(.18-i*.003),.551+i*.0009,
             1.241+math.cos(i*.49)*(.18-i*.003)) for i in range(40)]
    k.path([(0,.62,1.52),(.075,.56,1.449)]+coil,[.021]*42,k.rope,5)
    k.block((0,-.42,.02), (.17,.13,3.28), k.timber)
    return width


def tuple_point(v):
    return (v.x, v.z, -v.y)


def applique(k, n, point):
    """Cut the panels and emblems from one sheet so they flex together without overlaps."""
    linen, gold, red = k.cream, k.bloom[3], material("Poppy", "D34B31")
    ink, green = material("Deep water", "213E4D"), material("Leaf", "44734A")
    # The regular grid keeps even the unpainted parts supple in the wind.
    verts = [Vector((i/24,j/12)) for i in range(25) for j in range(13)]
    panels, colors = [], []

    def patch(color, *points):
        # Blender's constrained triangulation only fills counterclockwise outlines.
        if sum(x*v-y*u for (x,y),(u,v) in zip(points,points[1:]+points[:1])) < 0:
            points = points[::-1]
        panels.append(list(range(len(verts),len(verts)+len(points))))
        colors.append(color)
        verts.extend(Vector(p) for p in points)

    def oval(color, x, y, w, h, tilt=0):
        patch(color, *((x+w*math.cos(a)+tilt*math.sin(a),y+h*math.sin(a))
                       for a in (i*math.pi/12 for i in range(24))))

    def band(color, y, height):
        patch(color,(0,y),(1,y),(1,y+height),(0,y+height))

    def wave(color, y, depth):
        patch(color,(0,y-depth),(1,y-depth),
              *((i/32,y+.018*math.sin(i*math.pi/4)) for i in range(32,-1,-1)))

    def star(x,y,r):
        patch(linen,*((x+math.cos(a)*w,y+math.sin(a)*w*.84)
                      for i in range(8) for a,w in [(i*math.pi/4,r if i%2==0 else r*.25)]))

    if n == 1:  # First light across the bay
        band(linen,.91,.09)
        band(gold,.875,.019)
        oval(linen,.51,.41,.285,.234)
        oval(gold,.51,.41,.252,.209)
        for i in range(9):
            a = i*math.pi/8
            patch(gold,*((.51+math.cos(a+da)*r,.41+math.sin(a+da)*r*.82)
                         for da,r in ((-.075,.31),(0,.41),(.075,.31))))
        wave(ink,.397,.397)
        for y in (.36,.205,.06):
            wave(linen,y,.046)
        for x,y,r in ((.29,.743,.11),(.59,.782,.075)):
            patch(linen,(x-r,y),(x-.4*r,y),(x,y-.025),(x+.6*r,y+.01),
                  (x+r,y+.01),(x,y-.062))
    elif n == 3:  # A white heron lifting out of the reeds
        oval(gold,.59,.56,.285,.23)
        patch(ink,(.12,.3),(.42,.386),(.48,.348),(.18,.28),(.32,.34))
        patch(linen,(.13,.35),(.37,.418),(.21,.50),(.11,.73),(.26,.63),
              (.20,.775),(.37,.65),(.34,.827),(.51,.646),(.55,.49),
              (.66,.50),(.61,.59),(.65,.66),(.74,.686),(.81,.65),
              (.75,.61),(.707,.608),(.76,.505),(.74,.435),(.60,.38),(.43,.35))
        patch(gold,(.772,.658),(.958,.61),(.767,.619))
        oval(ink,.732,.651,.017,.013)
        for i in range(7):
            x = .06+i*.137
            h = .17+.08*math.cos(2*i)
            patch(k.rope,(x,.08),(x+.012,h),(x+.055,.08))
            patch(linen,(x,.08),(x+.109,h+.04),(x+.068,.08))
        band(ink,0,.105)
        band(gold,.9,.028)
    elif n == 4:  # Hibiscus to match the scalloped awning
        for y in (0,.92):
            band(linen,y,.08)
            for i in range(8):
                oval(linen,(i+.5)/8,.08 if y==0 else .92,.0625,.05)
        for i in range(5):
            a = i*math.tau/5+.25
            patch(linen,*((.5+math.cos(a+t)*r,.49+math.sin(a+t)*r*.79)
                          for t,r in ((0,.035),(-.59,.22),(-.52,.31),(-.26,.39),
                                      (0,.36),(.28,.4),(.52,.31),(.58,.22))))
            patch(red,*((.5+math.cos(a+t)*r,.49+math.sin(a+t)*r*.79)
                        for t,r in ((-.47,.085),(0,.235),(.47,.085))))
        oval(gold,.5,.49,.104,.08)
        patch(gold,(.48,.48),(.515,.46),(.758,.665),(.735,.677))
        for x,y in ((.735,.68),(.775,.65),(.69,.69)):
            oval(gold,x,y,.025,.021)
    elif n == 6:  # Harbour light
        for x,y in ((.19,.68),(.74,.845),(.31,.49),(.83,.435)):
            star(x,y,.048)
        for edge in (.04,.96):
            patch(k.rope,(.50,.62),(edge,.54),(edge,.695))
        patch(linen,(.29,.17),(.405,.57),(.595,.57),(.71,.17))
        for y in (.245,.405):
            w = .21-(y-.17)*.285
            patch(red,(.5-w,y),(.5+w,y),(.473+w,y+.09),(.527-w,y+.09))
        patch(linen,(.39,.56),(.61,.56),(.61,.70),(.39,.70))
        patch(gold,(.427,.572),(.573,.572),(.573,.682),(.427,.682))
        patch(red,(.31,.696),(.5,.817),(.69,.696))
        oval(gold,.50,.82,.023,.026)
        band(red,.92,.08)
        wave(k.teal[2],.212,.212)
        wave(linen,.16,.068)
        wave(red,.063,.063)
    elif n == 7:  # A carp turning upstream
        for y in (0,.93):
            band(ink,y,.07)
        patch(red,(.41,.43),(.18,.47),(.105,.57),(.38,.55))
        patch(red,(.55,.55),(.56,.76),(.71,.837),(.66,.65))
        patch(linen,(.16,.22),(.30,.305),(.42,.31),(.36,.40),(.315,.52),
              (.37,.64),(.51,.725),(.715,.73),(.85,.665),(.75,.575),(.637,.52),
              (.5,.49),(.45,.432),(.45,.353),(.61,.303),(.685,.174),(.466,.22),
              (.399,.275),(.312,.215))
        oval(red,.628,.638,.098,.084,.03)
        oval(ink,.743,.663,.025,.02)
        patch(red,(.475,.518),(.64,.465),(.763,.495),(.63,.558))
        patch(red,(.319,.523),(.37,.631),(.50,.575),(.438,.484))
        for x,y in ((.86,.75),(.79,.817),(.9,.864)):
            oval(linen,x,y,.029,.023)
    elif n == 9:  # Orchard ferry, with a gingham hem
        for i in range(12):
            for y in (0,.88):
                h = y+.06*(i%2)
                patch(green,(i/12,h),((i+1)/12,h),((i+1)/12,h+.06),(i/12,h+.06))
        patch(k.timber[1],(.47,.55),(.51,.56),(.55,.773),(.49,.753))
        oval(green,.665,.725,.136,.064,.08)
        oval(green,.367,.69,.105,.052,-.065)
        for d in (-1,1):
            oval(red,.5+d*.111,.437,.187,.189,.047*d)
        oval(linen,.327,.515,.032,.057,.027)

    points, _, faces, _, _, sources = geometry.delaunay_2d_cdt(verts, [], panels, 0, 1e-6)
    cloth = [point(1-u,h) for u,h in points]
    for face, layers in zip(faces,sources):
        k.c.face([cloth[i] for i in face], colors[max(layers)] if layers else k.canvas)


def sail(k, z, rise, reach, striped=False, design=None, foot=1.04):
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
    if design:
        applique(k,design,point)
    else:
        for i in range(24):
            cloth = k.cream if striped and (i//4)%2 else k.canvas
            for j in range(10):
                quad = [point(t/24,h/10) for t,h in [(i,j),(i+1,j),(i+1,j+1),(i,j+1)]]
                edge = k.red[1] if striped else k.teal[1] if k.ketch else k.cream
                k.c.face(quad,edge if j in (0,9) else cloth)
    if not design and not striped:
        # Compass rose sewn through both faces of the billowing cloth.
        for side in (-1,1):
            for i in range(8):
                a = math.tau*i/8
                for d in (-1,1):
                    corners = [point(.5+r*.34*math.sin(t),.5+r*.19*math.cos(t))+P(side*.035,0,0)
                               for t,r in ((a,0),(a+d*.65,.32),(a,1 if i%2==0 else .63))]
                    k.c.face(corners,k.brass if d==1 else k.teal[1] if k.ketch else k.red[1])
    for i in ([0,6] if design else range(7)):
        seam = [tuple_point(point(i/6,j/10)) for j in range(11)]
        k.path(seam,[.011 if i in (0,6) else .006]*11,k.plank[2],5)
    k.rod((0,top-.08,z),tuple_point(point(1,0)),.012,k.plank)
    k.rigs.append(("Yard", first, len(k.c.faces), P(0,foot,z)))
    k.rod((0,top-.08,z),(0,.84,1.79 if z > 0 else -1.54),.012,k.plank)
    k.rigs.append(("Pennant", len(k.c.faces), len(k.c.faces)+1, P(0,top,z)))
    k.c.face([P(0,top-.02,z),P(0,top-.31,z),P(0,top-.29,z-.74),
              P(0,top-.15,z-.51),P(0,top-.01,z-.74)], k.red[1])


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
            mat = k.plank[(i+j)%3] if woven else k.red[2] if i%2 else k.cream
            k.c.face(face,mat)

        for z in (-1.47,-.27):
            k.rod((*a,z),(*b,z),.025,k.brass if woven else k.cream)
        if woven:
            k.rod((*a,-1.47),(*a,-.27),.021,k.timber)
        else:
            k.blob(((a[0]+b[0])/2,(a[1]+b[1])/2-.035,-.27),
                   (abs(b[0]-a[0])*.57,.118,.035),mat,2,0)
    k.block((0,.41,-.88),(.85,.16,.36),k.red)
    for x in (-.32,-.16,0,.16,.32):
        k.block((x,.42,-.88),(.06,.17,.37),k.cream)


def fishing_gear(k, n, w):
    # Keep the spare rod to port, clear of the swinging boom.
    x = -.9*w
    def at(t):
        return (x-.32*t, .49+t, -1.04-.56*t)

    k.rod(at(-.13),at(.15),.062,k.iron,8)
    k.rod(at(.11),at(.16),.074,k.brass,8)
    k.rod(at(.15),at(.52),.036,k.rope)
    k.rod(at(.52),at(1.56),.024,k.iron,6,.009)
    for t in (.18,.48,.71,1.12,1.51):
        k.rod(at(t),at(t+.045),.04 if t < .5 else .024,k.red[1])
    u,y,z = at(.31)
    k.rod((u,y,z),(u,y,z+.11),.028,k.brass)
    for dx,r,mat in ((0,.091,k.iron),(.045,.073,k.brass),(.066,.037,k.iron)):
        k.rod((u+dx-.04,y,z+.113),(u+dx+.015,y,z+.113),r,mat,12)
    u,y,z = at(1.55)
    k.rod((u,y,z),(u,y-.29,z),.006,k.rope,5)
    k.lathe((u,y-.42,z),[(0,.015),(.065,.054),(.09,.054),(.145,.012)],
            [k.cream,k.brass,k.red[1]],8)

    # A landing net clipped outside the opposite quarter.
    x = w+.045
    k.rod((w*.91,.47,-.715),(x,.47,-.715),.034,k.brass)
    k.rod((x,.24,-.51),(x,.78,-.97),.031,k.timber)
    binding(k,(x,.44,-.68),(x,.54,-.765),.048,k.brass)
    def hoop(i,t):
        a = math.tau*i/16
        r = 1-.65*t
        return (x+.08-.19*t+.07*r*math.sin(a),.98+.224*r*math.sin(a)-.10*t,
                -1.15+.274*r*math.cos(a))
    for j in range(4):
        points = [hoop(i+j*.5,j/3) for i in range(17)]
        k.path(points,[.024 if not j else .008]*17,k.rope if not j else k.teal[1],5)
        if j:
            for i in range(16):
                k.rod(points[i],hoop(i+(j-1)*.5,(j-1)/3),.008,k.teal[1],4)
    k.rod((x,.75,-.94),hoop(14,0),.038,k.brass)

    # Insulated fish box with a gasket, folding handle and twin catches.
    z = -.87 if n in (1,2,5) else .815
    if n != 8:
        k.block((0,.45,z),(.59,.26,.32),k.teal[0],.04)
        k.block((0,.58,z),(.60,.032,.335),k.iron,.009)
        k.block((0,.627,z),(.625,.079,.35),k.cream,.026)
        for side in (-1,1):
            k.block((side*.185,.573,z+.174),(.065,.106,.035),k.brass,.009)
        k.path([(-.10,.66,z),(-.10,.716,z),(.10,.716,z),(.10,.66,z)],[.017]*4,k.iron)


def outfit(k, n, w):
    fishing_gear(k,n,w)
    if n in (1,7):
        for side in (-1,1):
            x = side*(w+.21)
            k.rod((x,.58,-.84),(x,.04,.88),.034,k.timber)
            k.block((x,.014,.98),(.072,.18,.55),k.plank,.032,pitch=-.29)
            k.rod((side*w,.46,-.43),(x,.46,-.43),.038,k.brass)
            binding(k,(x,.50,-.59),(x,.44,-.40),.048,k.rope)
    if n in (2,5,8):
        k.ketch = n == 8
        k.canvas = material("Boat sail", {2:"C4644A",5:"E4A242",8:"F3E6C4"}[n], .89)
        sail(k,.67,3.46,1.875 if n == 8 else 2.745,n == 2)
        if n == 8:
            sail(k,-.78,1.96,1.035)
    else:
        # Colour, boom height, rise and foot length in metres. Keep the mast ahead of the seat.
        color, foot, rise, length = {
            1: ("308C91",1.52,2.84,2.18),
            3: ("4A765E",1.56,3.08,2.43),
            4: ("DB6856",1.88,2.62,2.29),
            6: ("274C70",2.02,2.35,2.04),
            7: ("E59F3F",2.02,2.48,2.18),
            9: ("F4DBA8",1.65,2.89,2.42),
        }[n]
        k.canvas = material("Boat sail",color,.89)
        sail(k,.55,rise,length,design=n,foot=foot)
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
            k.lathe((x,.32,-.88),[(0,.23),(.29,.20),(.42,.115),(.42,.083),(.27,.079)],
                    [k.timber[1],k.timber[0],k.rope,k.iron])
            for i in range(10):
                a = math.tau*i/10
                k.rod((x+.24*math.cos(a),.34,-.88+.24*math.sin(a)),
                      (x+.12*math.cos(a),.75,-.88+.12*math.sin(a)),.017,k.plank)
            for y,r in ((.37,.24),(.57,.22),(.74,.13)):
                pts = [(x+r*math.cos(i*math.pi/6),y,-.88+r*math.sin(i*math.pi/6)) for i in range(13)]
                k.path(pts,[.021]*13,k.rope,5)
        for z in (.35,.59):
            k.rod((w,.5,z),(w+.13,.11,z),.022,k.timber)
            k.blob((w+.13,.13,z),(.13,.17,.13),k.brass)
    if n in (4,7):
        canopy(k,w,n == 7)
    if n == 6:
        k.block((0,.81,-.95),(.98,1.16,.97),k.cream)
        k.block((0,1.46,-.95),(1.17,.15,1.14),k.red)
        k.block((0,1.38,-.95),(1.12,.055,1.1),k.timber)
        for i in range(-3,4):
            k.block((i*.15,1.54,-.95),(.145,.035,1.08),k.red,.012)
        k.lantern(0,1.18,-.36)
        for side in (-1,1):
            for t in (-.21,.21):
                k.block((t,1.08,-.95+side*.49),(.403,.473,.035),k.timber)
                k.block((side*.49,1.08,-.95+t),(.035,.473,.403),k.timber)
                k.block((t,1.08,-.95+side*.49),(.34,.4,.045),k.teal)
                k.block((side*.49,1.08,-.95+t),(.045,.4,.34),k.teal)
            k.block((side*.49,.92,-.47),(.075,.95,.075),k.timber)
            for i in range(12):
                def ring(j):
                    return (side*.55,.67+.18*math.sin(j*math.pi/6),-.95+.18*math.cos(j*math.pi/6))
                k.rod(ring(i),ring(i+1),.046,k.cream if i%3 == 0 else k.red[1])
        k.lathe((0,1.53,-1.16),[(0,.10),(.26,.10),(.29,.16),(.34,.03)],k.iron)
    if n == 9:
        k.block((0,.48,-.86),(.78,.30,.44),k.timber)
        for y in (.43,.57):
            k.block((0,y,-.86),(.82,.10,.46),k.plank)
        for i in range(12):
            k.blob(((i%4-1.5)*.176,.66+k.rng.random()*.06,-.86+(i//4-1)*.14),
                   (.092,)*3,k.red if i%3 else k.leaf,2)
        k.path([(0,0,-1.36),(0,1.32,-1.36),(0,1.49,-1.17),(0,1.49,-.80)],
               [.053]*4,k.timber)
        k.lantern(0,1.29,-.80)


def finish(obj, k):
    """Share the village grain, retaining the three paint slots used by boats.rs."""
    texture(k, obj.name)
    for mat in obj.data.materials:
        if mat.name not in ("Hull", "Boat trim", "Boat sail"):
            continue
        tree = mat.node_tree
        tex = tree.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images["Village grain"]
        mix = tree.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1
        mix.inputs[7].default_value = mat.diffuse_color
        tree.links.new(tex.outputs[0], mix.inputs[6])
        tree.links.new(mix.outputs[2], tree.nodes["Principled BSDF"].inputs["Base Color"])
    uv = obj.data.uv_layers.active
    for face in obj.data.polygons:
        mat = obj.data.materials[face.material_index]
        for loop in face.loop_indices:
            v = obj.data.vertices[obj.data.loops[loop].vertex_index].co
            if mat.name in ("Hull", "Boat trim"):
                uv.data[loop].uv = ((v.y+v.x)*.43, v.z*3.2 + .05*math.sin(4*v.y))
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
    kit.rope = material("Hemp", "E2B77A")
    kit.seat = kit.red[1] if n in (2,4,7,9) else kit.teal[1]
    # Matte parts are combined into vertex paint. Keep the editable finishes separate.
    width = hull(kit,n,material("Hull",color,.82))
    outfit(kit,n,width)
    kit.c.build(name)
    bpy.context.view_layer.objects.active = bpy.data.objects[name]
    finish(bpy.data.objects[name], kit)
    rig_sails(bpy.data.objects[name], kit.rigs)
    bpy.ops.export_scene.gltf(filepath=str((scripts.parent / "assets/farm/upgrades") / (name+".glb")),export_format="GLB")
    if kit.rigs:
        bpy.ops.object.select_all(action="SELECT")
        bpy.ops.object.join()
    thumbnail((scripts.parent / "web/workspace/concepts/upgrades") / (name+".png"),
              view=(-7,-2,3.6) if kit.rigs else (7,-4,5))

for name in ("lantern", "flowers", "lights", "flags"):
    if wanted and name not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(105)
    ornament(kit, name)
    kit.c.build(name)
    bpy.ops.export_scene.gltf(filepath=str(scripts.parent / f"assets/farm/upgrades/bow-{name}.glb"),
                              export_format="GLB")
