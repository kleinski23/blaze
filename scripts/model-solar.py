"""Solar equipment for the farm, in three tiers. Run with Blender in background mode."""
import math
import runpy
from pathlib import Path

kit = runpy.run_path(str(Path(__file__).with_name('model-upgrades.py')))
box, drum, ring, roof, oval, cord, wheel, plant, material, pivot_box = (
    kit[k] for k in ('box','drum','ring','roof','oval','cord','wheel','plant','material','pivot_box'))
wood, pine, dark, gold, cream, red, patina, shadow, stone, teal = (
    kit[k] for k in ('wood','pine','dark','gold','cream','red','patina','shadow','stone','teal'))
cell = material('Solar cell','1D3A6B',.22,.45)
kit['mottled'](cell,.3,41)
charge = material('Charge light','8BE05A',.3)
glow = charge.node_tree.nodes.get('Principled BSDF').inputs
glow['Emission Color'].default_value = charge.diffuse_color
glow['Emission Strength'].default_value = 1.4
amber_fruit = material('Drying fruit','D9822F',.7)
signs = (-1,1)


def panel(x,y,z,w,d,cols,rows,tilt=.55):
    """A framed panel of cells, leaning back to face the sun over the front edge."""
    sin,cos = math.sin(tilt),math.cos(tilt)

    def part(name,u,v,n,size,mat):
        # u runs across, v up the slope, n out of the face.
        obj = pivot_box(name,(x+u, y+v*sin+n*cos, z-v*cos+n*sin),size,mat)
        obj.rotation_euler.x = tilt

    part('Backing',0,0,0,(w,.05,d),dark)
    for i in range(cols):
        for j in range(rows):
            part('Cell',(i-(cols-1)/2)*(w-.08)/cols,(j-(rows-1)/2)*(d-.08)/rows,.032,
                 ((w-.08)/cols-.022,.014,(d-.08)/rows-.022),cell)
    for s in signs:
        part('Rail',s*(w/2-.018),0,.038,(.038,.04,d),cream)
        part('Head',0,s*(d/2-.018),.038,(w,.04,.038),cream)


def footing(x,z,w=.3):
    box('Footing',(x,.07,z),(w,.14,w),stone,.03)


def deck(w,d):
    count = round(w/.2)
    for i in range(count):
        box('Plank',((i-(count-1)/2)*w/count,.09,0),(w/count-.01,.08,d),wood if i%3 else pine)
    for s in signs:
        box('Sleeper',(0,.04,s*d*.36),(w+.1,.08,.14),shadow)


def post(x,z,h,r=.055):
    drum(x,h/2,z,r,h,wood,segments=12)
    drum(x,h*.82,z,r*1.25,.06,gold,segments=12)


def inverter(x,y,z):
    box('Inverter',(x,y,z),(.4,.34,.2),teal,.03)
    box('Face',(x,y,z+.11),(.3,.22,.02),cream,.008)
    for i in range(3):
        oval('Lamp',(x-.08+i*.08,y+.05,z+.13),(.022,.022,.012),charge)
    box('Vents',(x,y-.05,z+.125),(.22,.05,.012),dark)


def array(t):
    if t == 0:
        footing(0,-.05)
        post(0,-.05,.86)
        panel(0,.98,0,1.15,.8,3,2)
        inverter(0,.46,.04)
    elif t == 1:
        for s in signs:
            for z,h in ((-.4,1.08),(.36,.62)):
                footing(s*.86,z,.26)
                post(s*.86,z,h)
        box('Spine',(0,.9,-.02),(2.0,.08,.08),shadow)
        for s in signs:
            panel(s*.58,.98,0,1.1,1.18,3,3,.54)
        inverter(0,.34,.3)
        cord('Lead',[(0,.52,.3),(0,.8,.05),(.2,.88,0)],.022,dark)
    else:
        drum(0,.07,0,.6,.14,stone,segments=10)
        drum(0,.18,0,.36,.09,stone,segments=10)
        drum(0,.82,0,.14,1.5,patina,segments=16)
        for y in (.34,1.1):
            drum(0,y,0,.165,.08,gold,segments=16)
        drum(0,1.6,0,.11,.42,dark,True,segments=16)
        box('Torque tube',(0,1.66,0),(2.5,.11,.11),shadow)
        for s in signs:
            panel(s*.66,1.8,0,1.22,1.5,3,4,.68)
        inverter(0,.62,.2)
        drum(0,2.5,-.5,.022,.5,gold)
        oval('Sun finder',(0,2.78,-.5),(.07,.07,.07),charge)


def cabinet(x,z,h):
    """A battery in an iron-bound case with its charge showing."""
    box('Case',(x,.13+h/2,z),(.5,h,.42),teal,.045)
    for y in (.15,.11+h):
        box('Band',(x,y,z),(.54,.06,.46),dark)
    for s in signs:
        drum(x+s*.13,.19+h,z,.045,.09,gold,segments=12)
    box('Gauge',(x,.13+h*.62,z+.22),(.34,h*.42,.02),cream,.008)
    for i in range(4):
        box('Charge',(x,.13+h*.45+i*h*.11,z+.235),(.22,h*.075,.012),charge,.003)
    wheel(x,.13+h*.22,z+.23,.085,red)


def bank(t):
    count = (1,2,3)[t]
    w = .58*count+.2
    h = (.62,.7,.84)[t]
    deck(w,.72)
    for i in range(count):
        x = (i-(count-1)/2)*.58
        cabinet(x,0,h)
    for i in range(count-1):
        x = (i-(count-2)/2)*.58
        cord('Bus bar',[(x-.16,h+.24,0),(x,h+.4,0),(x+.16,h+.24,0)],.026,gold)
    if t:
        for s in signs:
            post(s*(w/2-.04),-.36,h+.56,.04)
        for s in signs:
            a = .32*s
            box('Canopy',(0,h+.6-.02,s*.2-.06),(w+.2,.05,.46),red if t==2 else patina,
                .01)
        box('Ridge',(0,h+.64,-.06),(w+.26,.07,.1),gold)
    if t == 2:
        panel(0,h+.86,-.1,w-.3,.6,4,2,.5)


def sunpump(t):
    w = (1.5,2.1,2.7)[t]
    deck(w,1.1)
    x = -w/2+.42
    drum(x,.52,0,.3,.78,patina,segments=20)
    for y in (.2,.84):
        ring(x,y,0,.305,.03,gold)
    oval('Cap',(x,.91,0),(.3,.11,.3),gold)
    cord('Spout',[(x,1.0,0),(x+.02,1.3,.05),(x+.36,1.26,.3),(x+.42,1.0,.36)],.05,gold)
    roof(x+.42,.88,.36,.14,.13,gold,.05)
    for i in range(t+1):
        u = x+.72+i*.62
        post(u,-.24,.76+.04*i,.04)
        panel(u,.9+.04*i,-.18,.58,.7,2,3,.6)
        cord('Feed',[(u,.5,-.22),(u-.2,.18,.1),(x+.28,.3,0)],.028,dark)
    if t:
        drum(w/2-.35,.38,.28,.2,.34,dark,True,segments=16)
        wheel(w/2-.35,.38,.48,.2,red)
    if t == 2:
        for i,u in enumerate((-.1,.45)):
            box('Bed',(u,.2,.4),(.42,.16,.26),shadow)
            plant(u,.26,.4,.34,i)


def sundryer(t):
    w = (1.1,1.7,2.3)[t]
    h = (.5,.62,.74)[t]
    for s in signs:
        for z in (-.36,.36):
            box('Leg',(s*(w/2-.07),h/2,z),(.1,h,.1),wood)
        box('Side',(s*w/2,h+.18,0),(.07,.36,.92),pine)
    box('Tray floor',(0,h,0),(w,.05,.9),shadow)
    for z in (-.45,.45):
        box('Lip',(0,h+.08,z),(w,.16,.06),wood)
    for i in range(round(w/.19)):
        for j in range(3):
            u = -w/2+.16+i*.19
            if u < w/2-.1:
                oval('Slice',(u,h+.07,-.24+j*.24),(.062,.03,.062),
                     amber_fruit if (i+j)%3 else red)
    # The glazed lid stands open at the back, with cells along its crest.
    panel(0,h+.68,-.42,w,.46,(3,5,7)[t],2,1.05)
    for s in signs:
        box('Stay',(s*(w/2-.05),h+.42,-.42),(.045,.62,.045),gold)
    for i in range(t+1):
        x = (i-t/2)*.6
        drum(x,h*.5,.4,.14,.07,dark,True,segments=16)
        ring(x,h*.5,.45,.14,.018,gold,True)
        for k in range(3):
            box('Blade',(x,h*.5,.45),(.24,.035,.012),cream,roll=k*math.pi/3)
    box('Fan rail',(0,h*.5,.36),(w-.14,.08,.04),teal)


kit['build_paths'](array,bank,sunpump,sundryer)
