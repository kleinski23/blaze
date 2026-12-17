"""Gothic garden buildings and open gatehouses for the Assets canvas."""
import math
import runpy
from pathlib import Path

from mathutils import Vector

kit = runpy.run_path(str(Path(__file__).with_name('model-upgrades.py')))
box, drum, ring, roof, cord, planter, material = (
    kit[k] for k in ('box','drum','ring','roof','cord','planter','material'))
stone, cream, dark, gold, wood, shadow, pine = (
    kit[k] for k in ('stone','cream','dark','gold','wood','shadow','pine'))
masonry = kit['masonry']
farm = kit['farm']
slate = material('Blue slate','263F62',.48)
ash = material('Blue granite','797889',.86)
wine = material('Madder pennant','A32543',.78)
for i, mat in enumerate((slate,ash,wine)):
    kit['mottled'](mat,.2,91+i)
glass = []
for i, (name,hexcode) in enumerate((
        ('Cobalt','2559ED'),('Ruby','EB2149'),('Honey','FFB42F'),
        ('Peacock','05C6B0'),('Amethyst','9545D8'))):
    mat = material('Stained glass '+name,hexcode,.18)
    kit['mottled'](mat,.46,121+i)
    bsdf = mat.node_tree.nodes.get('Principled BSDF').inputs
    bsdf['Alpha'].default_value = .81
    bsdf['Emission Color'].default_value = mat.diffuse_color
    bsdf['Emission Strength'].default_value = .46
    mat.surface_render_method = 'BLENDED'
    glass.append(mat)
signs = (-1,1)


def panel(points,mat):
    obj = farm['mesh']('Inlay',points,[tuple(range(len(points)))],mat)
    uv = obj.data.uv_layers.new()
    for i,(x,y,z) in enumerate(points):
        uv.data[i].uv = (x+z,y)


def bar(a,b,r,mat):
    start,end = (Vector(farm['point'](*p)) for p in (a,b))
    obj = box('Moulding',(0,0,0),(r,(end-start).length,r),mat,r*.12)
    obj.location = (start+end)/2
    obj.rotation_euler = (end-start).to_track_quat('Z','Y').to_euler()


def rose(x,y,z,r,t):
    count = 8 + 2*t
    def point(a,rho):
        return x+rho*r*math.cos(a), y+rho*r*math.sin(a), z
    for i in range(count):
        a = math.tau*i/count
        da = math.pi/count
        inner = point(a,.21)
        left,right = point(a-da,.59),point(a+da,.59)
        tip = point(a,.97)
        panel([inner,left,tip,right],glass[(i+t)%5])
        panel([left,point(a-da,.98),tip],glass[2])
        panel([right,tip,point(a+da,.98)],glass[2])
        panel([inner,right,point(a+2*da,.21)],glass[3])
        for p in (left,right):
            bar(inner,p,r*.034,dark)
            bar(p,tip,r*.036,dark)
    for radius,thick,mat in ((1,.08,stone),(.91,.024,gold),(.21,.042,gold)):
        ring(x,y,z,r*radius,r*thick,mat,True)
    drum(x,y,z,r*.175,.046,glass[2],True)


def arch(z,w,h,depth,mat,fill=False):
    # Build the arch as individual wedge stones, leaving the passage open.
    for s in signs:
        for i in range(5):
            box('Jamb',(s*(w+.115),h*(i+.5)/5,z),(.23,h/5-.009,depth),mat)
        box('Capital',(s*(w+.115),h,z),(.34,.14,depth+.1),cream)
        def curve(u,outer):
            a = math.pi*u/3
            radius = 2*w + outer
            return s*(radius*math.cos(a)-w-outer*.5*u),h+radius*math.sin(a)
        for i in range(8):
            a,b = i/8+.002,(i+1)/8-.002
            edge = [curve(a,0),curve(b,0),curve(b,.25),curve(a,.25)]
            if fill:
                for side in signs:
                    face = z+side*(depth/2-.035)
                    u,v = curve(i/8,.23),curve((i+1)/8,.23)
                    panel([(u[0],u[1],face),(v[0],v[1],face),
                           (v[0],h+math.sqrt(3)*w+.18,face),(u[0],h+math.sqrt(3)*w+.18,face)],ash)
            points = [(x,y,z+side*depth/2) for side in signs for x,y in edge]
            faces = [(0,1,2,3),(7,6,5,4)] + [(j,j+4,(j+1)%4+4,(j+1)%4) for j in range(4)]
            if s<0:
                faces = [f[::-1] for f in faces]
            obj = farm['mesh']('Voussoir',points,faces,cream if i%3==1 else mat)
            uv = obj.data.uv_layers.new()
            for loop in obj.data.loops:
                x,y,d = points[loop.vertex_index]
                uv.data[loop.index].uv = (x+d,y)
            obj.modifiers.new('Worn edges','BEVEL').width = .012


def spire(x,y,z,r,h,mat):
    for i in range(4):
        roof(x,y+i*h/4,z,r*(1-i/4),h*.28,mat,r*(.72-i/4) if i<3 else .015)
    drum(x,y+h+.06,z,.026,.24,gold)
    kit['oval']('Finial',(x,y+h+.17,z),(.06,)*3,gold)


def bay(x,y,z,w,h,t):
    # Vertical stained glass set in a lead diamond lattice on the side wall.
    for j in range(3):
        for i in range(2):
            u = z + (i-.5)*w/2
            v = y + (j+.5)*h/3
            corners = [(x,v+dy*h/6,u+dz*w/4) for dy,dz in ((-1,-1),(1,-1),(1,1),(-1,1))]
            mid = [(x,v+dy*h/6,u+dz*w/4) for dy,dz in ((0,-1),(1,0),(0,1),(-1,0))]
            panel(mid,glass[(t+i+j)%5])
            for k in range(4):
                panel([corners[k],mid[k],mid[k-1]],glass[0 if j%2 else 3])
                bar(mid[k],mid[k-1],.026,dark)
    box('Mullion',(x,y+h/2,z),(.075,h,.06),gold)
    for j in range(4):
        box('Rail',(x,y+h*j/3,z),(.058,.042,w),dark)


def hall(t,chapel):
    bays = t+2
    d = bays*.59
    eave = 2.84 if chapel else 2.62
    ridge = eave+(1.55 if chapel else 1.08)
    box('Floor',(0,.09,0),(2.94,.18,2*d+.2),wood)
    for s in signs:
        x = 1.35*s
        box('Plinth',(x,.32,0),(.25,.48,2*d),ash)
        box('Cornice',(x,eave,0),(.22,.17,2*d+.24),stone)
        for i in range(bays):
            z = i*1.18-d+.59
            bay(x,.53,z,1.16,eave-.53,t+int(chapel))
            if not chapel:
                planter(.92*s,.39,z,6)
            else:
                box('Pew',(.74*s,.45,z),(.74,.13,.43),wood)
                box('Back',(.74*s,.64,z-.2),(.74,.56,.1),shadow)
        for i in range(bays+1):
            z = i*1.18-d
            masonry(x,eave/2,z,.23,eave,.2,stone)
            box('Foot',(x,.23,z),(.43,.46,.36),ash)
            bar((x,eave,z),(0,ridge,z),.12,gold if not chapel else stone)
            if chapel:
                # A stepped buttress, each stage shallower under a sloped cap.
                for low,high,out in ((.4,1.15,.42),(1.15,1.85,.27),(1.85,2.4,.14)):
                    masonry(x+s*(out/2+.1),(low+high)/2,z,out,high-low,.24,ash)
                    bar((x+s*(out+.12),high-.02,z),(x+s*.08,high+out*.7,z),.09,cream)
                spire(x,eave+.04,z,.18,.44,slate)
        for j in range(6):
            a,b = j/6,(j+1)/6
            def edge(u,z):
                return (s*1.4*u,ridge-(ridge-eave)*u,z)
            if chapel:
                box('Slate course',(s*1.4*(a+b)/2,ridge-(ridge-eave)*(a+b)/2,0),
                    (.39,.09,2*d+.24),slate,.012,roll=-s*math.atan((ridge-eave)/1.4))
            else:
                panel([edge(a,-d),edge(a,d),edge(b,d),edge(b,-d)],glass[(3,0,3,4,3,0)[j]])
                bar(edge(b,-d),edge(b,d),.05,dark)
    box('Ridge',(0,ridge,0),(.16,.14,2*d+.34),gold)
    for s in signs:
        z = d*s
        for side in signs:
            masonry(side*1.05,eave/2,z,.57,eave,.18,stone)
            bar((side*1.46,eave-.05,z),(0,ridge+.11,z),.17,cream)
        arch(z,.54,.94,.28,stone)
        box('Oak door',(0,.78,z), (1.1,1.56,.1),shadow)
        for i in range(8):
            box('Door plank',((i-3.5)*.13,.77,z+.07*s),(.12,1.48,.04),wood)
        for level in (.38,1.17):
            box('Door strap',(0,level,z+.105*s),(1.01,.074,.026),dark)
        ring(.14,.81,z+.17*s,.075,.017,gold,True)
        radius = .73 if chapel else .535
        center = eave+.105
        # Leave a real circular opening between the gable and the tracery.
        for i in range(32):
            def boundary(j):
                a = math.tau*j/32
                u,v = math.cos(a),math.sin(a)
                reach = max(abs(u)/1.35,-v/(center-1.35),
                            (v+abs(u)*(ridge-eave)/1.35)/(ridge-center))
                return (radius*u,center+radius*v,z),(u/reach,center+v/reach,z)
            p,q = boundary(i)
            r,b = boundary(i+1)
            panel([p,q,b,r],slate)
        rose(0,center,z+.05*s,radius,t)
    for i in range(2):
        box('Step',(0,.05+.09*i,d+.39-.16*i),(1.51,.105,.34),stone)
    if t:
        for s in (signs if t==2 else (-1,)):
            x = s*1.4
            h = ridge+.22
            masonry(x,h/2,d-.28,.74,h,.76,ash)
            for y in (.22,eave,h):
                box('Band',(x,y,d-.28),(.86,.13,.88),stone)
            for i in signs:
                box('Lancet',(x+i*.141,h-.54,d+.116),(.168,.71,.025),glass[2])
                box('Reveal',(x+.38*s,h-.54,d-.28+i*.141),(.029,.71,.168),glass[0])
            spire(x,h+.08,d-.28,.67,1.41 if chapel else .84,slate if chapel else gold)
    if t==2:
        drum(0,ridge,-.64,.45,.58,stone)
        spire(0,ridge+.27,-.64,.61,1.14,slate)


def cloister(t):
    hall(t,False)


def chapel(t):
    hall(t,True)


def gate(t):
    w = 1.04+.13*t
    h = 1.46
    peak = h+math.sqrt(3)*w
    depth = .38+.46*t
    arch(0,w,h,depth,ash,fill=t>0)
    for s in signs:
        x = s*(w+.88)
        height = (h+.55, peak+.47, peak+.75)[t]
        if t==0:
            masonry(x-s*.34,height/2,0,.62,height,.62,ash,trim=stone)
            box('Cap',(x-s*.34,height+.07,0),(.78,.14,.78),stone,.03)
            spire(x-s*.34,height+.14,0,.52,.6,slate)
            box('Lantern',(x-s*.34,h*.86,.34),(.17,.25,.05),glass[2])
            box('Lantern hood',(x-s*.34,h*.86+.17,.35),(.27,.06,.1),gold)
            box('Banner',(x-s*.34,h*.47,.33),(.3,.62,.04),wine)
            continue
        if t==1:
            drum(x,height/2,0,.74,height,ash,segments=12)
            for i in range(1,round(height/.42)):
                ring(x,i*.42,0,.74,.014,shadow)
            for y in (.21,height*.55,height-.1):
                drum(x,y,0,.81,.17,stone)
            spire(x,height,0,.96,1.47,slate)
        else:
            masonry(x,height/2,0,1.28,height,depth+.6,ash)
            for y in (.18,height*.57,height-.14):
                box('Belt',(x,y,0),(1.43,.17,depth+.72),stone)
            for i in (-1,0,1):
                for side in signs:
                    box('Merlon',(x+.52*i,height+.18,side*(depth/2+.17)),(.29,.38,.32),stone)
            spire(x,height,0,.94,1.52,slate)
        front = .74 if t==1 else depth/2+.31
        box('Banner',(x,height-.99,front),(.59,1.38,.063),wine)
        box('Crossbar',(x,height-.3,front+.04),(.84,.07,.075),gold)
        box('Lozenge',(x,height-.91,front+.045),(.26,.26,.033),gold,roll=math.pi/4)
        for y in (.53,1.27):
            box('Inset',(x,y,front),(.125,.51,.044),dark)
        if t==2:
            cord('Chain',[(s*w,2.43,depth/2),(s*w,1.05,1.52),(s*w*.94,.15,2.2)],.038,dark)
    if t:
        box('Gallery',(0,peak+.22,0),(w*2+.58,.54,depth),ash)
        for i in range(7):
            box('Parapet',((i-3)*.426,peak+.6,0),(.26,.31,depth),stone)
        rose(0,peak+.18,depth/2+.1,.444,t)
    length = 3 if t==2 else depth+.68
    for i in range(11):
        box('Threshold',(0,.062,(i+.5)*length/11-depth/2-.12),
            (2*w,.124,length/11-.012),wood if i%2 else pine)
    for s in signs:
        box('Binding',(s*w*.85,.132,length/2-depth/2-.12),(.095,.025,length),dark)


kit['build_paths'](cloister,chapel,gate)
