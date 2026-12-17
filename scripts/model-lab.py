"""The breeding lab: a work bench with flasks, a seedling under glass and a lamp over it.
Run with Blender in background mode."""
import runpy
from pathlib import Path

kit = runpy.run_path(str(Path(__file__).with_name('model-upgrades.py')))
box, drum, ring, oval, cord, plant, material = (
    kit[k] for k in ('box','drum','ring','oval','cord','plant','material'))
wood, pine, dark, gold, cream, red, patina, shadow, teal = (
    kit[k] for k in ('wood','pine','dark','gold','cream','red','patina','shadow','teal'))
tonic = material('Tonic','7DB04A',.2)
amber = material('Extract','D9822F',.2)
berry = material('Essence','8C4A78',.2)


def flask(x,z,mat,r=.09):
    oval('Flask',(x,.84+r,z),(r,r,r),mat)
    drum(x,.84+r*2.2,z,r*.32,r*.9,cream,segments=10)
    drum(x,.84+r*2.7,z,r*.4,.035,wood,segments=10)


def lab():
    for x in (-.86,.86):
        for z in (-.28,.28):
            box('Leg',(x,.4,z),(.1,.8,.1),wood)
    box('Bench top',(0,.8,0),(1.9,.08,.72),pine,.02)
    box('Lower shelf',(0,.26,0),(1.75,.06,.6),wood)
    # Jars of seed stock underneath.
    for i,mat in enumerate((tonic,amber,berry,amber,tonic)):
        x = -.62+i*.31
        drum(x,.4,.06,.1,.22,mat,segments=14)
        drum(x,.53,.06,.11,.05,dark,segments=14)
    for x,mat,r in ((-.68,tonic,.12),(-.44,amber,.09),(-.24,berry,.075)):
        flask(x,.12,mat,r)
    # A burner and the coil it feeds.
    drum(.02,.9,.08,.08,.12,dark,segments=12)
    flask(.02,.08,amber,.07)
    cord('Coil',[(.02,1.08,.08),(.1,1.2,.02),(.22,1.1,0),(.3,1.16,-.04),(.34,.98,0)],.02,gold)
    flask(.34,0,tonic,.07)
    # The seedling under its bell.
    drum(.66,.9,0,.17,.12,red,segments=16)
    plant(.66,.95,0,.3,3)
    for y in (.97,1.28):
        ring(.66,y,0,.22,.012,gold)
    drum(.66,1.52,0,.02,.1,gold,segments=8)
    # Back board with its lamp.
    for x in (-.9,.9):
        box('Post',(x,1.18,-.32),(.08,.76,.08),wood)
    box('Board',(0,1.3,-.34),(1.75,.4,.05),teal,.015)
    for i in range(3):
        box('Label',(-.55+i*.34,1.3,-.3),(.24,.17,.015),cream,.006)
    box('Awning',(0,1.6,-.24),(2.0,.07,.32),patina,.012)
    box('Ridge',(0,1.65,-.34),(2.06,.06,.08),gold)
    oval('Lamp',(.66,1.5,-.02),(.05,.04,.05),gold)
    cord('Arm',[(.66,1.54,-.3),(.66,1.66,-.14),(.66,1.54,-.02)],.018,dark)


kit['export'](kit['out'],'lab',lab,join=True)
kit['thumbnail'](kit['images'] / 'lab.png')
