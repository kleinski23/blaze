"""Clockwork garden collection. Run with Blender in background mode."""
import math
import runpy
from pathlib import Path

import bpy

kit = runpy.run_path(str(Path(__file__).with_name('model-upgrades.py')))
box, drum, ring, roof, oval, cord, wheel, planter, material = (
    kit[k] for k in ('box','drum','ring','roof','oval','cord','wheel','planter','material'))
wood, pine, dark, gold, pane, cream, red, patina, shadow = (
    kit[k] for k in ('wood','pine','dark','gold','pane','cream','red','patina','shadow'))
stone,plant = kit['stone'],kit['plant']
copper = material('Hammered copper','B85E37',.36,.56)
ink = material('Midnight enamel','203848',.33,.24)
for i,mat in enumerate((copper,ink)):
    kit['mottled'](mat,.45,71+i)


def luminous(name,color,tint):
    mat = material(name,color,.22)
    shader = mat.node_tree.nodes.get('Principled BSDF')
    shader.inputs['Emission Color'].default_value = (*tint,1)
    shader.inputs['Emission Strength'].default_value = 1.5
    return mat


amber = luminous('Sun diode','FFC25D',(1,.4,.055))
aqua = luminous('Aether cell','60F5EB',(.035,.73,.78))
signs = (-1,1)


def polar(n):
    for i in range(n):
        a = math.tau*i/n
        yield a, math.cos(a), math.sin(a)


def base(w,d):
    count = round(w/.21)
    for i in range(count):
        box('Plank',((i-(count-1)/2)*w/count,.115,0),(w/count-.008,.14,d),wood if i%3 else shadow)
    for s in signs:
        for i in range(round(w/.34)):
            n = round(w/.34)
            box('Kerb',((i-(n-1)/2)*w/n,.055,s*(d/2+.08)),(w/n-.016,.11,.13),stone,.024)
        box('Kerb end',(s*(w/2+.07),.055,0),(.13,.11,d+.29),stone,.024)
    for s in signs:
        box('Runner',(0,.05,s*d*.36),(w,.1,.12),dark)
        box('Fascia',(0,.13,s*d/2),(w,.11,.044),ink)
        for x in (-.43,0,.43):
            drum(x*w,.13,s*(d/2+.029),.028,.035,gold,True)


def dial(x,y,z,r):
    drum(x,y,z,r,.1,ink,True)
    drum(x,y,z+.06,r*.86,.035,cream,True)
    ring(x,y,z+.085,r*.91,.018,gold,True)
    for i in range(7):
        a = math.pi*i/6
        box('Index',(x+.65*r*math.cos(a),y+.65*r*math.sin(a),z+.085),(.035,.012,.012),dark,0,roll=a)
    box('Pointer',(x+.14*r,y+.1*r,z+.102),(r,.024,.018),red,roll=.7)
    drum(x,y,z+.12,.029,.018,dark,True)


def vessel(x,y,z,r,h,mat):
    drum(x,y+h/2,z,r,h,mat)
    for level in (.08,.9):
        ring(x,y+h*level,z,r,.035,gold)
    oval('Crown',(x,y+h,z),(r,.15,r),copper)
    drum(x,y+h+.14,z,.095,.09,gold)
    for _,u,v in polar(12):
        oval('Rivet',(x+r*u,y+h*.81,z+r*v),(.023,)*3,gold)


def cog(x,y,z,r):
    wheel(x,y,z,r,gold)
    for a,u,v in polar(14):
        box('Tooth',(x+(r+.052)*u,y+(r+.052)*v,z),(.085,r*.23,.068),copper,.007,roll=a)


def lamp(x,y,z,r):
    roof(x,y,z,r,.22,copper,r*.36)
    ring(x,y,z,r,.026,gold)
    drum(x,y+.26,z,.095,.11,ink)
    oval('Arc lamp',(x,y-.055,z),(.46*r,.14,.46*r),amber)
    for _,u,v in polar(8):
        oval('Diode',(x+.8*r*u,y-.026,z+.8*r*v),(.035,)*3,cream)


def lumen(t):
    if t == 0:
        base(1.18,.93)
        vessel(-.28,.18,0,.22,.38,ink)
        cord('Crook',[(-.28,.66,0),(-.28,1.53,0),(.06,1.77,0),(.36,1.58,0)],.052,gold)
        lamp(.36,1.28,0,.38)
        dial(-.28,.44,.22,.14)
        planter(.28,.34,.15,3)
        return
    base(2.6,1.34)
    for s in signs:
        x = s*1.08
        vessel(x,.19,0,.18,.57,ink)
        drum(x,1.46,0,.066,1.5,copper)
        for y in (1,1.85,2.19):
            drum(x,y,0,.098,.092,gold)
        cog(x,.61,.22,.165)
        cord('Bus',[(x,.84,0),(x*1.23,1.4,0),(x,2.13,0)],.029,dark)
    box('Bridge',(0,2.16,0),(2.34,.15,.16),ink)
    if t == 1:
        for x in (-.65,0,.65):
            lamp(x,1.82,0,.314)
        planter(0,.34,0,9)
    else:
        for s in signs:
            box('LED bar',(0,1.79,.42*s),(2,.11,.17),copper)
            for x in (-.89,.89):
                cord('Hanger',[(x,2.13,0),(x,1.85,.42*s)],.025,gold)
            for i in range(12):
                drum((i-5.5)*.16,1.708,.42*s,.059,.067,amber if i%3 else aqua)
            planter(0,.34,s*.32,9)
        for x in (-.62,0,.62):
            ring(x,2.17,0,.27,.032,gold,True)
            drum(x,2.17,0,.178,.23,ink,True)
            drum(x,2.17,.13,.11,.04,aqua,True)
        dial(0,1.98,.24,.18)


def tide(t):
    base(1.64+t*.49,1.38)
    if t == 0:
        vessel(-.29,.19,0,.39,.94,patina)
        dial(-.29,.78,.4,.18)
        cord('Swan neck',[(-.29,1.29,0),(-.18,1.6,0),(.48,1.42,0),(.5,1.11,0)],.055,gold)
        roof(.5,.99,0,.19,.14,copper,.055)
        planter(.49,.33,.1,3)
        wheel(-.29,.43,.47,.136,red)
        return
    vessel(-.54,.19,-.05,.404,1.25,ink)
    dial(-.54,1.04,.35,.194)
    for i in range(4):
        ring(-.54,.41+i*.105,-.05,.42,.027,copper)
    if t == 1:
        drum(.4,.75,0,.47,.55,patina,True)
        cog(.4,.75,.365,.43)
        cord('Intake',[(-.54,1.59,0),(-.3,1.93,0),(.4,1.68,0),(.4,1.21,0)],.07,copper)
        for s in signs:
            box('Cradle',(.4+s*.28,.33,0),(.13,.4,.58),shadow)
    else:
        vessel(.57,.19,-.05,.404,1.25,patina)
        for x in (-.54,.57):
            cord('Manifold',[(x,1.57,0),(x,1.95,0),(0,2,0)],.065,gold)
        drum(0,2,0,.12,.54,dark)
        for a,u,v in polar(5):
            cord('Arm',[(0,2.23,0),(.56*u,2.36,.56*v),(1.23*u,2.19,1.23*v)],.044,copper)
            roof(1.23*u,2.07,1.23*v,.13,.14,gold,.05)
            drum(1.23*u,2.06,1.23*v,.107,.035,aqua)
        for x in (-.72,-.36,0,.36,.72):
            drum(x,.48,.41,.085,.39,gold,True)
            wheel(x,.48,.62,.13,red)
        box('Distributor',(0,.48,.42),(1.88,.23,.21),ink)


def draft(t):
    base(1.42+.53*t,1.3)
    if t == 0:
        vessel(0,.18,0,.3,.37,ink)
        drum(0,.73,0,.09,.4,gold)
    else:
        for s in signs:
            x = (.63 if t==1 else .87)*s
            vessel(x,.19,-.06,.268,1.19+t*.16,patina if s==1 else ink)
            for i in range(5):
                ring(x,.5+i*.15,-.06,.275,.025,copper)
            cord('Flue',[(x,1.69,-.06),(x,1.95,-.06),(x*1.38,2.1,-.06)],.097,copper)
            dial(x,1.25,.22,.142)
        box('Cabinet',(0,.79,-.05),(1,1.2,.66),ink)
        for i in range(4):
            box('Louvre',(0,.32+i*.09,.316),(.81,.045,.11),gold)
    y = 1.37 if t==0 else 1.21
    r = .57 if t<2 else .72
    drum(0,y,.12,r,.39,dark,True)
    ring(0,y,.35,r,.055,copper,True)
    for a,u,v in polar(8):
        blade = oval('Impeller',(.55*r*u,y+.55*r*v,.36),(.39*r,.115,.053),patina)
        blade.rotation_euler.y = -.38-a
    for radius in (.45,.77,1):
        ring(0,y,.45,r*radius,.017,gold,True)
    for i in range(3):
        box('Guard',(0,y,.46),(r*2,.029,.03),gold,roll=i*math.pi/3)
    drum(0,y,.48,.144,.13,copper,True)
    drum(0,y,.56,.078,.04,aqua,True)
    if t==2:
        box('Saddle',(0,1.96,.12),(.5,.12,.36),ink)
        drum(0,2.2,.12,.05,.44,gold)
        ring(0,2.3,.12,.12,.022,copper)
        roof(0,2.4,.12,.2,.14,copper,.06)
        oval('Beacon',(0,2.6,.12),(.1,.13,.1),amber)
        for s in signs:
            cog(s*.83,.47,.34,.19)


def atrium(t):
    r = .75+.26*t
    h = .88+.5*t
    drum(0,.13,0,r+.07,.26,stone,segments=16)
    drum(0,.27,0,r-.06,.07,shadow)
    for y in (.065,.28,h+.24):
        ring(0,y,0,r,.058,copper)
    for a,u,v in polar(8):
        drum(r*u,.25+h/2,r*v,.045,h,gold)
        drum(r*u,.33,r*v,.081,.19,ink)
        if v<.99:
            cord('Rib',[(r*u,h+.24,r*v),(.76*r*u,h+.74*r,.76*r*v),(0,h+.98*r,0)],.031,copper)
    bpy.ops.mesh.primitive_cylinder_add(vertices=24,radius=r-.02,depth=h,
        location=(0,0,.25+h/2),end_fill_type='NOTHING')
    bpy.context.object.data.materials.append(pane)
    oval('Crystal dome',(0,h+.24,0),(r,.72*r,r),pane)
    roof(0,h+.85*r,0,.28,.23,copper,.096)
    oval('Finial',(0,h+.85*r+.27,0),(.092,.13,.092),amber)
    for i,(u,v,size) in enumerate(((0,0,.72),(-.42,.24,.5),(.42,.2,.54),(-.3,-.36,.56),(.34,-.34,.48))):
        plant(u*r,.3,v*r,size*(.82+.3*t),i)
    lamp(0,h+.04,0,.32)
    if not t:
        box('Door',(0,.6,r),(.48,.7,.07),ink)
        ring(0,.72,r+.05,.13,.025,gold,True)
        drum(0,.72,r+.035,.12,.03,aqua,True)
    if t:
        for s in signs:
            x = s*r
            vessel(x,.14,.67,.24,h*.62,ink)
            cord('Return',[(x,h*.62+.27,.67),(x*1.16,h+.05,.44),(x,h+.24,0)],.039,gold)
            planter(.45*s,.9,-.23,4)
        for i in range(3):
            box('Stair',(0,.05+.1*i,r+.38-.16*i),(.94,.1,.22),wood)
        box('Door',(0,.81,r),(.68,1.11,.095),ink)
        ring(0,1.02,r+.08,.217,.034,gold,True)
        drum(0,1.02,r+.065,.2,.04,aqua,True)
        wheel(0,.55,r+.13,.135,copper)
    if t==2:
        for s in signs:
            x = s*1.54
            drum(x,.23,-.34,.49,.44,wood)
            drum(x,.94,-.34,.46,1.04,pane)
            for i in range(3):
                roof(x,1.44+.14*i,-.34,.59-.14*i,.18,patina,.39-.14*i)
            for _,u,v in polar(6):
                drum(x+.46*u,.97,-.34+.46*v,.029,1.13,gold)
            planter(x,.62,-.34,4)
            cog(s*.87,1.57,.97,.235)


kit['build_paths'](lumen,tide,draft,atrium)
