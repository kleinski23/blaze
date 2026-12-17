"""Build Orchard Farm upgrade models and matching transparent board renders."""
import math
import runpy
from pathlib import Path

import bpy
from mathutils import Vector

root = Path(__file__).resolve().parents[1]
farm = runpy.run_path(str(root / 'scripts/model-farm.py'))
box, material, cord, export = (farm[k] for k in ('box','material','cord','export'))
wood = material('Cedar', 'AB603A', .72)
pine = material('Honey pine', 'E1A55B', .72)
teal = material('Sea enamel', '277670', .45)
dark = material('Cast iron', '283D40', .48, .36)
gold = material('Copper', 'E89043', .38, .42)
pane = material('Sea glass', '63B2B2', .19)
pane.node_tree.nodes.get('Principled BSDF').inputs['Alpha'].default_value = .24
pane.surface_render_method = 'BLENDED'
cream = material('Ivory', 'FFE8B5', .6)
red = material('Vermilion', 'BB4532', .5)
leaf = material('Sage', '669547', .8)
signs = (-1, 1)
stone = material('Salt washed limestone', 'D7BC95', .92)
patina = material('Verdigris', '458F85', .56, .2)
shadow = material('Walnut', '603727', .85)

def finish_surface(mat):
    # Keep the original shop palette and grain independent of the exported meshes.
    name = mat.name.lower().replace(' ', '-')
    nodes = mat.node_tree
    shader = nodes.nodes["Principled BSDF"]
    for channel in ('color', 'normal'):
        path = root / 'doc/art-reference/shop-finishes' / f'{name}-{channel}.png'
        if channel == 'normal' and not path.exists():
            continue
        tex = nodes.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(str(path))
        tex.image.pack()
        if channel == 'normal':
            tex.image.colorspace_settings.name = 'Non-Color'
            bend = nodes.nodes.new("ShaderNodeNormalMap")
            bend.inputs["Strength"].default_value = 0.48
            nodes.links.new(tex.outputs["Color"], bend.inputs["Color"])
            nodes.links.new(bend.outputs["Normal"], shader.inputs["Normal"])
        else:
            nodes.links.new(tex.outputs["Color"], shader.inputs["Base Color"])


for finish in (wood, pine, shadow, teal, gold, dark, red, stone, patina, cream, leaf):
    finish_surface(finish)


def mottled(mat,strength,seed):
    """Soft, tiling patches of lighter and darker colour, so flat paint reads as worn."""
    def shade(u,v):
        patch = sum(math.sin(math.tau*(a*u+b*v)+seed*c) for a,b,c in ((1,2,1.3),(3,-1,2.1),(2,3,.7)))
        return 1 + strength*patch/6
    farm['surface'](mat,shade)


def pivot_box(name,center,size,mat,roll=0):
    obj = box(name,(0,0,0),size,mat,roll=roll)
    obj.location = farm['point'](*center)
    return obj


def oval(name,center,radii,mat):
    # Small studs and leaves share the same low-resolution profile.
    bpy.ops.mesh.primitive_uv_sphere_add(segments=10,ring_count=6,location=farm['point'](*center))
    obj = bpy.context.object
    obj.name = name
    obj.scale = radii[0],radii[2],radii[1]
    obj.data.materials.append(mat)
    for face in obj.data.polygons:
        face.use_smooth = True
    return obj


def roof(x,y,z,r,h,mat,top=.03):
    bpy.ops.mesh.primitive_cone_add(vertices=16,radius1=r,radius2=top,depth=h,location=(x,-z,y+h/2))
    bpy.context.object.data.materials.append(mat)


def ring(x,y,z,r,tube,mat,front=False):
    bpy.ops.mesh.primitive_torus_add(major_segments=32, minor_segments=6,
        major_radius=r,minor_radius=tube,location=(x,-z,y),
        rotation=(math.pi/2 if front else 0,0,0))
    bpy.context.object.data.materials.append(mat)


def wheel(x,y,z,r,mat):
    ring(x,y,z,r,.045,mat,True)
    ring(x,y,z,r-.057,.014,gold,True)
    for i in range(4):
        box('Spoke',(x,y,z),(2*r,.048,.045),mat,roll=i*math.pi/4)
    drum(x,y,z,.105,.17,dark,True)
    drum(x,y,z+.1,.064,.06,gold,True)


leaf_deep = material('Deep fan leaf', '3F6B35', .82)
amber_bud = material('Amber bud', 'C9953F', .7)
plum_bud = material('Plum bud', '8A5A86', .7)


def fan(x,y,z,r,turn,mat):
    """A palmate leaf: seven pointed leaflets drooping a little from one stalk."""
    for k,reach in enumerate((.45,.7,.9,1,.9,.7,.45)):
        a = turn + (k-3)*.52
        u,v = math.cos(a), math.sin(a)
        length,wide = r*reach, r*reach*.13
        points = [(x,y,z),
                  (x+u*length*.45-v*wide, y+length*.16, z+v*length*.45+u*wide),
                  (x+u*length, y-length*.08, z+v*length),
                  (x+u*length*.45+v*wide, y+length*.16, z+v*length*.45-u*wide)]
        farm['mesh']('Leaflet',points,[(0,1,2,3)],mat)


def plant(x,y,z,size,seed=0):
    """One young plant: fan leaves in three tiers about a stalk, topped by a bud."""
    drum(x,y+size*.45,z,size*.045,size*.9,leaf_deep,segments=8)
    for tier,(height,reach,count) in enumerate(((.24,.68,4),(.5,.56,4),(.74,.4,3))):
        for i in range(count):
            fan(x,y+size*height,z,size*reach,seed*.9+tier*.8+i*math.tau/count,
                leaf if (i+tier)%2 else leaf_deep)
    for i,(rise,girth) in enumerate(((.86,.13),(.98,.1),(1.08,.06))):
        oval('Bud',(x,y+size*rise,z),(size*girth,size*girth*1.25,size*girth),
             plum_bud if seed%3==2 else amber_bud)


def planter(x,y,z,count):
    width = count*.16
    box('Soil',(x,y+.05,z),(width-.03,.14,.27),shadow)
    slats = max(2,round(width/.15))
    for i in range(slats):
        u = x + (i-(slats-1)/2)*width/slats
        box('Slat',(u,y,z+.16),(width/slats-.012,.27,.04),pine if i%2 else wood)
        box('Slat',(u,y,z-.16),(width/slats-.012,.27,.04),pine if i%2 else wood)
    for s in signs:
        box('End',(x+s*width/2,y,z),(.045,.29,.36),shadow)
        box('Lip',(x,y+.13,z+s*.17),(width+.05,.045,.06),shadow)
    plants = max(1,round(width/.3))
    for i in range(plants):
        u = x + (i-(plants-1)/2)*width/plants
        plant(u,y+.11,z,.34 if i%2 else .42,i)


def drum(x,y,z,r,h,mat,front=False,segments=24):
    bpy.ops.mesh.primitive_cylinder_add(vertices=segments, radius=r, depth=h, location=(x,-z,y),
        rotation=(math.pi/2 if front else 0,0,0))
    obj = bpy.context.object
    obj.data.materials.append(mat)
    rim = obj.modifiers.new('Rolled edge', 'BEVEL')
    rim.width = min(.018,h/4)
    rim.segments = 1 if segments < 24 else 2


def masonry(x,y,z,w,h,d,mat,course=.3,trim=None):
    """A stone pier or wall built up in courses, every other one stepped in."""
    rows = max(1,round(h/course))
    step = h/rows
    for i in range(rows):
        inset = .035 if i%2 else 0
        box('Course',(x,y-h/2+step*(i+.5),z),(w-inset,step-.014,d-inset),
            trim if trim and i%3==1 else mat,.022)


def house(t):
    depth = 1.4 + t
    wall = (.48,1.8,2.15)[t]
    for row in range(t+1):
        planter(0,.18,depth*(row-t/2)/(t+1),10)
    for s in signs:
        box('Ridge flashing',(.6*s,wall+.37,0),(1.41,.055,.074),teal,roll=-s*.48)
        for i in range(t+3):
            z = depth*((i+.5)/(t+3)-.5)
            box('Foundation',(1.17*s,.12,z),(.24,.24,depth/(t+3)-.016),stone,.024)
        for u in (.32,.9):
            box('Glazing bar',(u*s,wall+.64-u*.52,0),(.045,.05,depth+.12),teal)
        if t:
            box('Shelf',(.87*s,.83,0),(.48,.083,depth-.1),pine)
            for i in range(t+2):
                z = (i-(t+1)/2)*.58
                roof(.87*s,.87,z,.12,.23,red,.17)
                oval('Seedling',(.87*s,1.16,z),(.16,.22,.17),leaf)
        else:
            box('Apron',(0,.38,s*depth/2),(2.34,.22,.09),pine)
            box('Latch',(.74*s,.38,.765),(.13,.24,.045),dark)
            drum(.74*s,.41,.8,.035,.05,gold,True)
    for s in signs:
        box('Sill',(0,.15,s*depth/2),(2.5,.3,.12),wood)
        box('Bed',(1.16*s,.15,0),(.12,.3,depth),pine)
        if t:
            box('Glazing',(s*1.16,wall/2,0),(.05,wall,depth),pane)
            box('Gable',(0,wall/2,s*depth/2),(2.32,wall,.06),pane)
            triangle = [(-1.16,wall,s*depth/2),(1.16,wall,s*depth/2),(0,wall+.62,s*depth/2)]
            farm['mesh']('Gable pane',triangle,[(0,1,2) if s == 1 else (2,1,0)],pane)
            box('Transom',(0,wall,s*depth/2),(2.45,.12,.13),wood)
        a = -.48*s
        box('Skylight',(.61*s,wall+.3,0),(1.39,.07,depth+.12),pane,roll=a)
        box('Gutter',(1.24*s,wall,0),(.11,.13,depth+.33),teal)
        for i in range(t+3):
            z = depth*(i/(t+2)-.5)
            box('Rafter',(.61*s,wall+.34,z),(1.46,.10,.10),pine,roll=a)
            box('Upright',(1.18*s,wall/2,z),(.12,wall,.12),wood)
        for y in (.34,wall*.66):
            box('Rail',(s*1.19,y,0),(.09,.075,depth),pine)
    box('Ridge',(0,wall+.68,0),(.17,.14,depth+.35),teal)
    if t:
        z = depth/2+.08
        box('Door',(0,.83,z),(.84,1.66,.1),teal)
        box('Window',(0,1.15,z+.06),(.62,.68,.05),dark)
        for u in signs:
            for v in signs:
                box('Light',(.16*u,1.15+.17*v,z+.09),(.26,.28,.025),cream)
            box('Hinge',(-.35,.46+.22*u,z+.12),(.21,.052,.035),dark)
            box('Canopy',(.34*u,1.85,z+.16),(.83,.082,.68),teal,roll=-.38*u)
        drum(.29,.66,z+.13,.055,.11,gold,True)
        for i in range(2):
            box('Step',(0,.06+i*.11,z+.42-.2*i),(1.11,.12,.38),stone,.028)
        for x in (-.46,0,.46):
            box('Frame',(x,.86,z+.10),(.08,1.72,.1),pine)
        for s in signs:
            planter(.91*s,.2,z+.16,4)
        for s in signs:
            cord('Downpipe',[(1.24*s,wall,depth/2),(1.37*s,wall-.2,depth/2),(1.37*s,.25,depth/2),(1.48*s,.12,depth/2)],.048,gold)
    if t == 2:
        for i in range(4):
            box('Buttress',(1.37,.53,1.64-i*1.08),(.11,1.2,.13),wood,roll=.38)
        drum(-1.54,.5,1.03,.34,1,patina)
        for y in (.1,.94):
            ring(-1.54,y,1.03,.344,.035,gold)
        for z in (-.8,.8):
            box('Vent',(0,2.92,z),(.68,.6,.68),teal)
            for y in (2.83,2.99,3.15):
                box('Louvre',(0,y,z),(.78,.05,.78),pine)
            for s in signs:
                box('Cap',(.23*s,3.32,z),(.58,.09,.94),red,roll=-s*.5)


def press(t):
    for i in range(8):
        box('Trestle plank',((i-3.5)*.22,.065,0),(.21,.13,1.5),wood if i%2 else pine)
    for s in signs:
        box('Knee brace',(.42*s,1.54,0),(.61,.105,.14),shadow,roll=-.83*s)
        for y in (.28,1.65,1.91):
            box('Strap',(.63*s,y,0),(.21,.103,.25),dark)
            drum(.63*s,y,.14,.034,.04,gold,True)
    for y in (.49,1.03):
        for i in range(12):
            a = math.tau*i/12
            oval('Stud',(.51*math.cos(a),y,.51*math.sin(a)),(.027,)*3,cream)
    drum(0,.089,.89,.185,.17,patina)
    ring(0,.182,.89,.183,.019,gold)
    drum(0,.174,.89,.16,.01,shadow)
    for i in range(5):
        oval('Apple',(-.36+.065*(i%2),.22+.11*(i//3),.45+.113*(i%3)),(.074,)*3,red)
    for s in signs:
        box('Foot',(.63*s,.12,0),(.18,.24,1.24),wood)
        box('Frame',(.63*s,1,0),(.16,1.85,.19),teal if t else wood)
        drum(.63*s,1.79,.11,.056,.05,gold,True)
    box('Yoke',(0,1.78,0),(1.58,.22,.24),pine)
    drum(0,.32,0,.68,.14,dark)
    for i in range(20):
        a = i*math.pi/10
        drum(.43*math.cos(a),.78,.43*math.sin(a),.069,.78,pine if i%2 else wood)
    for y in (.51,1.04):
        drum(0,y,0,.507,.082,gold if t else dark)
    drum(0,1.19,0,.44,.1,wood)
    drum(0,1.66,0,.075,.89,dark)
    for i in range(7):
        drum(0,1.3+.055*i,0,.095,.027,gold)
    box('Handle',(0,2.1,0),(1.16,.07,.08),wood)
    for s in signs:
        oval('Grip',(s*.57,2.1,0),(.10,.09,.09),red)
    box('Spout',(0,.33,.72),(.16,.09,.32),gold)
    if t:
        drum(.82,1.17,.15,.088,.55,dark,True)
        wheel(.82,1.17,.37,.49,teal)
        drum(1.12,1.51,.51,.053,.31,wood,True)
        for i in range(14):
            a = math.tau*i/14
            box('Gear tooth',(.65+.232*math.cos(a),1.76+.232*math.sin(a),.17),(.084,.051,.08),gold,roll=a)
        drum(.65,1.76,.17,.21,.075,dark,True)
        drum(.65,1.76,.24,.072,.09,gold,True)
    if t == 2:
        for i in range(5):
            ring(-1,.36+.12*i,0,.364,.026,gold)
        cord('Pressure line',[(-1,1.22,0),(-.91,2.25,-.18),(0,2.22,-.17),(0,1.82,0)],.047,dark)
        box('Pump base',(-1,.09,0),(.82,.18,.89),shadow)
        drum(-1,.62,0,.34,1.24,teal)
        for y in (.12,1.18):
            drum(-1,y,0,.36,.09,gold)
        cord('Feed',[(-1,1.2,0),(-1,1.52,0),(-.63,1.52,0)],.062,gold)
        drum(-1,.92,.34,.17,.1,cream,True)
        box('Needle',(-1,.92,.4),(.22,.024,.03),red,roll=.8)


def water(t):
    h = (.14,.98,1.86)[t]
    for s in signs:
        if t:
            pivot_box('Cross tie',(.48*s,h/2,0),(.1,math.hypot(.96,h),.09),shadow).rotation_euler.x = s*math.atan(.96/h)
        for z in signs:
            box('Footing',(.48*s,.095,.48*z),(.31,.19,.31),stone,.033)
            drum(.48*s,h-.08,.568*z,.04,.06,gold,True)
    for i in range(8):
        box('Drip tray',((i-3.5)*.115,.043,.93),(.105,.085,.44),wood)
    wheel(0,h+.41,.91,.145,red)
    for i in range(16):
        a = math.tau*i/16
        oval('Rivet',(.685*math.cos(a),h+.68,.685*math.sin(a)),(.028,)*3,gold)
    for s in signs:
        for z in signs:
            box('Leg',(.48*s,h/2,.48*z),(.14,h,.14),wood)
        box('Brace',(0,h/2,.48*s),(math.hypot(.96,h),.1,.09),pine,roll=s*math.atan(h/.96))
    box('Deck',(0,h,0),(1.43,.15,1.43),wood)
    drum(0,h+.69,0,.62,1.25,shadow)
    for i in range(18):
        a = i*math.pi/9
        plank = pivot_box('Stave',(.618*math.cos(a),h+.69,.618*math.sin(a)),(.082,1.24,.207),
                    (pine,wood)[i%2] if not t else (patina,teal)[i%2])
        plank.rotation_euler.z = -a
    for y in (.16,.68,1.25):
        drum(0,h+y,0,.68,.08,dark)
    cord('Tap',[(0,h+.36,.57),(0,h+.36,.89),(0,h+.19,.89)],.055,gold)
    ring(0,h+1.33,0,.65,.043,wood)
    if not t:
        drum(0,h+1.32,0,.613,.024,pane)
        for i in range(3):
            box('Cover',((i-1)*.175,h+1.407,0),(.16,.062,1.32),wood)
    if t:
        for i in range(4):
            roof(0,h+1.31+.117*i,0,.87-.19*i,.16,red,.64-.19*i)
        for i in range(8):
            a = i*math.pi/4
            cord('Roof seam',[(r*math.cos(a),h+1.85-.61*r,r*math.sin(a)) for r in (.09,.86)],.015,gold)
        drum(0,h+1.81,0,.09,.13,gold)
    if t == 2:
        for x in (.62,.96):
            box('Ladder',(x,1.3,.71),(.06,2.6,.06),dark)
        for i in range(10):
            box('Rung',(.79,.16+i*.25,.71),(.38,.05,.06),gold)
        cord('Supply',[(-.67,0,0),(-.67,1.65,0),(-.91,1.65,0),(-.91,2.86,0),(-.6,2.86,0)],.078,gold)


def mill(t):
    hub = 1.54 + .66*t
    radius = .49 + .12*t
    if not t:
        for s in signs:
            box('Skid',(.36*s,.09,0),(.2,.18,1.12),shadow)
            box('A-frame',(.19*s,.8,0),(.14,1.65,.17),pine,roll=.24*s)
            box('Crossbeam',(0,.41,.11*s),(.97,.14,.09),wood)
        box('Nacelle',(0,hub,-.05),(.62,.55,1.12),teal)
        box('Tail spar',(0,hub,-.92),(.095,.1,1.25),wood)
        box('Fin',(0,hub,-1.46),(.085,.58,.51),red)
        drum(0,.61,0,.079,1.22,gold)
        drum(0,.42,0,.14,.52,patina)
        cord('Outlet',[(0,.56,0),(.55,.56,0),(.7,.4,0)],.055,gold)
        roof(.7,0,0,.16,.29,wood,.21)
        ring(.7,.29,0,.21,.02,dark)
    else:
        roof(0,0,0,radius+.22,hub,stone,radius-.1)
        for i in range(3):
            ring(0,.12+i*.18,0,radius+.2-i*.021,.089,shadow if i==0 else wood)
        for i in range(4):
            roof(0,hub+.18+i*.17,0,radius+.2-i*.18,.235,teal if t==1 else red,radius-.04-i*.18)
        drum(0,hub+1,0,.079,.29,gold)
        box('Door',(0,.52,radius+.16),(.48,1,.14),wood)
        drum(0,1,radius+.15,.24,.14,wood,True)
        drum(0,.98,radius+.25,.14,.08,cream,True)
        for s in signs:
            box('Jamb',(.27*s,.5,radius+.23),(.07,1,.09),shadow)
            box('Shutter',(s*(radius+.07),1.23,0),(.13,.49,.4),teal)
            box('Glass',(s*(radius+.14),1.23,0),(.04,.34,.28),cream)
        if t==2:
            drum(0,1.62,0,1.15,.12,wood)
            for i in range(16):
                a = i*math.pi/8
                u,v = math.cos(a), math.sin(a)
                box('Baluster',(1.09*u,1.86,1.09*v),(.06,.43,.06),pine)
                brace = pivot_box('Corbel',(.92*u,1.39,.92*v),(.09,.57,.09),shadow,roll=-.76)
                brace.rotation_euler.z = -a
            ring(0,2.08,0,1.09,.045,teal)
            planter(.72,.21,.74,4)
            planter(-.72,.21,.74,4)
    z = (.63,1.03,1.32)[t]
    drum(0,hub,z/2,.115,z+.18,dark,True)
    for i in range(4 if t<2 else 6):
        a = i*math.tau/(4 if t<2 else 6)+.55
        length = 1.17+.31*t
        def spar(r,offset,w,h,depth,mat):
            x = r*math.cos(a)-offset*math.sin(a)
            y = hub+r*math.sin(a)+offset*math.cos(a)
            box('Sail',(x,y,z+depth),(w,h,.044),mat,.008,roll=a)
        spar(length/2,0,length,.071,0,shadow)
        spar(.69*length,.153,.62*length,.275,.024,cream)
        spar(.69*length,.304,.62*length,.034,.05,pine)
        for j in range(6):
            spar((.4+j*.116)*length,.15,.038,.34,.055,wood)
        spar(.923*length,.15,.09,.28,.057,red if t!=2 else teal)
    drum(0,hub,z+.09,.18,.14,teal,True)
    drum(0,hub,z+.18,.098,.08,gold,True)


thumbnail = runpy.run_path(str(root / 'scripts/thumbnail.py'))['thumbnail']

out = root / 'assets/farm/upgrades'
images = root / 'web/workspace/concepts/upgrades'
for folder in (out,images):
    folder.mkdir(parents=True,exist_ok=True)
def build_paths(*paths):
    for build in paths:
        for tier in range(3):
            name = f'{build.__name__}-{tier+1}'
            export(out,name,lambda: build(tier),join=True)
            thumbnail(images / f'{name}.png')


if __name__ == '__main__':
    build_paths(house,press,water,mill)
