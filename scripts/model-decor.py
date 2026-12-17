"""Standalone shop decorations. Coordinates are metres, with the front facing +Z."""
import math
import runpy
import sys
from pathlib import Path

shop = runpy.run_path(str(Path(__file__).with_name('model-shops.py')))
kit = shop['kit']
box, pivot, drum, oval, cord, ring, cone, blossom, badge = (
    shop[key] for key in ('box','pivot','drum','oval','cord','ring','cone','blossom','badge'))
wood, pine, walnut, brass, ivory, stone, teal, iron, red, sage, jade = (
    shop[key] for key in ('wood','pine','walnut','brass','ivory','stone','teal','iron','red','sage','jade'))
ink, plum, coral, blue, milk, honey, mint, pink, lavender = (
    shop[key] for key in ('ink','plum','coral','blue','milk','honey','mint','pink','lavender'))
sides = (-1,1)


def radial(n):
    for i in range(n):
        a = i*math.tau/n
        yield a, math.cos(a), math.sin(a)


def disk(x,y,z,r,mat):
    drum(x,y,z,r,.014,mat,True)


def foliage(x,y,z,r,a,mat=sage):
    leaf = oval('Leaf',(x,y,z),(r*.36,r,r*.19),mat)
    leaf.rotation_euler.y = a


def spray(x,y,z,n,colors,size=.1):
    for i in range(n):
        u = (i-(n-1)/2)*size*1.26
        h = size*(3.8+(i%2)*1.24-.15*abs(i-n/2))
        box('Stem',(x+u/2,y+h/2,z),(.014,math.hypot(u,h),.014),sage,.004,roll=-math.atan2(u,h))
        foliage(x+u*.75,y+h*.61,z+.015,size*1.18,(-1)**i*.84)
        blossom(x+u,y+h,z+.04,size,colors[i%len(colors)])


def flowers(i):
    if i == 0:
        box('Window box',(0,.127,0),(1.24,.254,.31),wood)
        for x in sides:
            box('Strap',(.48*x,.128,0),(.08,.26,.32),iron)
        spray(0,.23,0,9,(red,milk,coral))
    elif i == 1:
        ring(0,.47,0,.36,.054,walnut,True)
        for a,u,v in radial(16):
            foliage(.36*u,.47+.36*v,.065,.124,1-a)
            if u<.45 or v<0:
                blossom(.36*u,.47+.36*v,.102,.083,red if u<0 else ivory)
        box('Ribbon',(.19,.21,.096),(.09,.37,.028),plum,roll=.33)
    elif i == 2:
        box('Pergola rail',(0,.785,0),(1.72,.083,.13),walnut)
        for j in range(11):
            x = (j-5)*.15
            foliage(x,.78,.05,.158,1.04)
            for k in range(3+j%5):
                oval('Wisteria',(x+.03*math.cos(k*3),.695-k*.097,.055),(.095-k*.008,.098,.087),plum if k<3 else lavender)
    elif i == 3:
        cone(0,.04,0,.14,.288,pine,.3)
        ring(0,.32,0,.3,.023,walnut)
        for _,u,v in radial(3):
            cord('Sling',[(.27*u,.26,.27*v),(0,1.02,0)],.012,brass)
        spray(0,.29,0,5,(pink,coral,ivory),.082)
        ring(0,1.065,0,.06,.011,iron,True)
    elif i == 4:
        box('Crate',(0,.177,0),(.78,.35,.53),walnut)
        for j in range(3):
            box('Lath',(0,.062+j*.115,.282),(.78,.087,.036),pine)
        for j in range(3):
            x = (j-1)*.249
            box('Stem',(x,.61,0),(.026,.85,.029),sage)
            foliage(x-.06,.72,.04,.151,-.8)
            y = 1.17 if j==1 else .97
            blossom(x,y,.085,.217,honey)
            disk(x,y,.17,.079,walnut)
    elif i == 5:
        drum(0,.05,0,.21,.1,wood)
        oval('Vase',(0,.283,0),(.173,.226,.173),blue)
        drum(0,.477,0,.088,.138,blue)
        ring(0,.544,0,.09,.016,brass)
        spray(0,.536,0,5,(lavender,plum,ivory),.079)
    elif i == 6:
        for s in sides:
            box('Post',(.67*s,.82,0),(.1,1.64,.144),pine)
            box('Foot',(.67*s,.054,0),(.25,.108,.56),walnut)
        for j in range(13):
            a = j*math.pi/12
            x,y = .67*math.cos(a),1.6+.67*math.sin(a)
            box('Arch',(x,y,0),(.192,.12,.144),wood,roll=a+math.pi/2)
            foliage(x,y,.086,.16,-a)
            blossom(x,y,.124,.108,red if j%2 else pink)
        for j in range(8):
            foliage(-.67,.38+j*.16,.095,.15,(-1)**j*.8)
    elif i == 7:
        box('Trug',(0,.11,0),(.85,.22,.35),pine)
        ring(0,.27,0,.242,.018,walnut,True)
        for s in sides:
            spray(s*.211,.186,.074,4,(milk,honey),.073)
    elif i == 8:
        box('Trellis',(0,.09,0),(.76,.18,.28),wood)
        for j in range(4):
            box('Slat',((j-1.5)*.206,.82,0),(.044,1.31,.049),pine)
        for j in range(6):
            box('Rung',(0,.32+j*.21,0),(.773,.043,.056),walnut)
            x = .23*math.cos(j*1.44)
            foliage(x,.34+j*.21,.06,.144,.84)
            blossom(x,.38+j*.21,.082,.116,coral if j%2 else ivory)
    else:
        box('Cart',(0,.37,0),(1.055,.245,.68),teal)
        for s in sides:
            kit['wheel'](-.22,.287,.39*s,.242,walnut)
            box('Leg',(.41,.16,.27*s),(.063,.32,.063),pine)
            box('Handle',(.697,.461,.27*s),(.518,.061,.065),wood,roll=.32)
        for s in sides:
            spray(0,.45,.146*s,7,(lavender,milk,red,coral),.101)


def pots(i):
    mat = (coral,blue,jade,walnut,milk,teal,stone,plum,brass,ink)[i]
    r = (.23,.26,.33,.34,.213,.25,.33,.205,.255,.32)[i]
    h = (.32,.46,.24,.44,.32,.58,.34,.49,.33,.38)[i]
    if i==4:
        for s in sides:
            for z in sides:
                box('Stand',(.17*s,.268,.17*z),(.042,.536,.042),pine)
    y = .286 if i==4 else .045
    drum(0,y/2,0,r*.89,y if i!=4 else .044,wood)
    if i in (1,5,7):
        oval('Belly',(0,y+h*.47,0),(r,h*.496,r),mat)
        cone(0,y+h*.61,0,r*.8,h*.41,mat,r*.61)
        lip = r*.65
    else:
        cone(0,y,0,r*.76,h,mat,r)
        lip = r
    ring(0,y+h,0,lip,.028,mat if i%2==0 else brass)
    drum(0,y+h-.01,0,lip*.96,.022,walnut)
    if i in (1,5,7):
        for a,u,v in radial(12):
            dot = pivot('Diamond',(r*u,y+h*.48,r*v),(.027,.074,.074),ivory,.006)
            dot.rotation_euler = (math.pi/4,0,-a)
    if i==3:
        for a,u,v in radial(14):
            slat = pivot('Stave',(r*.91*u,y+h/2,r*.91*v),(.062,h,.125),pine if u>0 else wood)
            slat.rotation_euler.z = -a
        for level in (.12,.87):
            ring(0,y+h*level,0,r,.024,iron)
    if i==8:
        cord('Spout',[(.146,.19,0),(.4,.26,0),(.56,.49,0)],.043,brass)
        ring(-.26,.26,0,.17,.029,brass,True)
    if i==9:
        for a,u,v in radial(24):
            drum(r*.96*u,y+h/2,r*.96*v,.026,h,brass if v>.9 else ink)
    top = y+h
    if i in (0,1,2):
        return
    if i in (3,6):
        for j in range(3):
            x = (j-1)*.127
            oval('Cactus',(x,top+.16,0),(.095,.33 if j==1 else .21,.11),sage)
            blossom(x,top+(.47 if j==1 else .32),.049,.06,pink)
    elif i==5:
        for j in range(5):
            x = (j-2)*.102
            box('Reed',(x/2,top+.35,0),(.017,.743,.017),pine,roll=-x*1.35)
            foliage(x,top+.77,0,.2,-x*1.35,ivory)
    elif i==7:
        spray(0,top,0,5,(red,coral,pink),.075)
    else:
        for j in range(11):
            x = (j-5)*.056
            foliage(x,top+.173+.135*math.cos(j*3),.106*math.cos(j),.26 if i!=9 else .42,x*3,sage if j%2 else jade)


def poster(i):
    bg = (plum,blue,coral,ink,teal,ivory,jade,red,ink,milk)[i]
    fg = ink if i in (5,9) else ivory
    box('Frame',(0,.576,0),(.866,1.15,.066),walnut if i%2 else pine)
    box('Paper',(0,.576,.037),(.802,1.084,.012),bg,.002)
    box('Rule',(0,.298,.053),(.682,.01,.009),fg,0)
    if i==0:
        for j in range(3):
            blossom((j-1)*.182,.825 if j==1 else .552,.059,.183,(ivory,pink,coral)[j])
    elif i==1:
        disk(.116,.834,.056,.14,honey)
        for j in range(4):
            cord('Wave',[(k*.085-.34,.448+j*.079+.037*math.sin(k*1.37+j),.076) for k in range(9)],.018,mint if j%2 else milk)
    elif i==2:
        for a,u,v in radial(18):
            box('Ray',(.276*u,.696+.276*v,.061),(.122,.026,.011),ivory,.002,roll=a)
        disk(0,.696,.068,.188,honey)
    elif i==3:
        ring(0,.7,.07,.239,.014,brass,True)
        for j in range(7):
            disk(.29*math.cos(j*2.3),.696+.28*math.sin(j*1.43),.077,.025,ivory)
        disk(0,.7,.079,.122,lavender)
    elif i==4:
        badge(0,.704,.076,.332,teal,ivory)
    elif i==5:
        for x,y,z in ((-.126,.764,.06),(.132,.556,.094)):
            disk(x,y,z,.194,coral)
            for a,u,v in radial(8):
                box('Segment',(x+.087*u,y+.087*v,z+.015),(.166,.014,.015),ivory,0,roll=a)
        foliage(.168,.863,.07,.111,.79)
    elif i==6:
        disk(.13,.859,.057,.125,honey)
        for j in range(3):
            x = (j-1)*.159
            z = .072+j*.012
            kit['farm']['mesh']('Summit',[(x-.212,.376,z),(x+.212,.376,z),(x,.721+j*.074,z)],
                                [(0,1,2)],(blue,ivory,teal)[j])
    elif i==7:
        for s in sides:
            disk(.091*s,.61,.08+.012*s,.205,ivory)
        box('Stem',(0,.837,.087),(.031,.181,.014),walnut,roll=-.14)
        foliage(.094,.923,.08,.125,.97)
    elif i==8:
        disk(.033,.786,.071,.215,ivory)
        for j in range(5):
            box('Reflection',(.033+.035*math.sin(j*2),.548-.047*j,.067),
                (.31-.047*j,.024,.014),lavender)
        for x,y in ((-.25,.919),(-.186,.746),(.278,.977),(.294,.596)):
            disk(x,y,.071,.021,honey)
    else:
        box('Stem',(0,.68,.057),(.014,.652,.012),teal)
        for j in range(8):
            s = (-1)**j
            foliage(.084*s,.446+.069*j,.07,.122,s*.92,teal if j%3 else sage)


def neon(i):
    color = (pink,mint,honey,pink,mint,pink,honey,mint,pink,mint)[i]
    width = 1.37 if i!=9 else 1.69
    box('Backing',(0,.405,0),(width,.79,.087),walnut,.04)
    box('Enamel',(0,.405,.046),(width-.037,.752,.039),ink,.018)
    if i in (0,1,2,9):
        if i==0:
            for j in range(2):
                box('Underline',(0,.206-j*.06,.102),(.89,.02,.025),mint)
        elif i==1:
            for s in sides:
                foliage(s*.472,.654,.095,.092,s*.74,mint)
        elif i==2:
            for s in sides:
                box('Dash',(0,.402+s*.265,.098),(1.12,.019,.028),pink)
        else:
            for s in sides:
                drum(s*.735,.421,.103,.04,.052,honey,True)
    else:
        x,y = -.364,.413
        if i==3:
            cord('Heart',[(x+u,y+v,.117) for u,v in ((0,-.22),(-.204,.045),(-.133,.174),(0,.093),(.133,.174),(.204,.045),(0,-.22))],.022,pink)
        elif i==4:
            badge(x,y,.096,.227,ink,mint)
        elif i==5:
            for a,u,v in radial(5):
                ring(x+.118*u,y+.118*v,.108,.082,.013,pink,True)
            ring(x,y,.111,.052,.014,honey,True)
        elif i==6:
            ring(x,y,.105,.125,.019,honey,True)
            for a,u,v in radial(8):
                box('Ray',(x+.193*u,y+.193*v,.114),(.068,.024,.031),honey,roll=a)
        elif i==7:
            ring(x+.158,y,.104,.072,.014,mint,True)
            cord('Cup',[(x-.131,y+.05,.119),(x-.092,y-.141,.119),(x+.088,y-.141,.119),(x+.131,y+.05,.119),(x-.131,y+.05,.119)],.016,mint)
            for s in sides:
                cord('Steam',[(x+s*.051,y+.098,.112),(x+s*.074,y+.166,.112),(x+s*.044,y+.23,.112)],.011,honey)
        else:
            disk(x,y,.108,.214,pink)
            disk(x+.079,y+.049,.129,.186,ink)


def accents(i):
    if i==0:
        for s in sides:
            pivot('Board',(0,.59,s*.163),(.772,1.121,.058),walnut).rotation_euler.x = -.28*s
        pivot('Chalk',(0,.61,.204),(.67,.86,.034),ink).rotation_euler.x = -.28
        badge(0,.467,.261,.146,ink,ivory)
    elif i==1:
        drum(0,.422,0,.405,.107,walnut,True)
        disk(0,.422,.063,.362,ivory)
        for a,u,v in radial(12):
            box('Index',(.303*u,.422+.303*v,.092),(.061,.018,.023),ink,roll=a)
        for a in (.75,2.51):
            box('Hand',(.112*math.cos(a),.422+.112*math.sin(a),.104),(.237,.025,.024),ink,roll=a)
        disk(0,.422,.124,.035,brass)
    elif i==2:
        box('Plinth',(0,.05,0),(.42,.1,.42),wood)
        drum(0,.337,0,.156,.489,honey)
        for a,u,v in radial(6):
            drum(.178*u,.338,.178*v,.018,.499,iron)
        cone(0,.58,0,.256,.18,teal,.063)
        ring(0,.827,0,.094,.018,brass,True)
    elif i==3:
        for j in range(4):
            box('Board',(0,.212+j*.382,0),(1.311,.073,.42),pine)
        for s in sides:
            box('Side',(.619*s,.728,0),(.074,1.456,.412),wood)
        for j in range(3):
            for k in range(5):
                x = (k-2)*.221
                drum(x,.39+j*.382,0,.086,.251,(teal,coral,ivory)[(j+k)%3])
                drum(x,.532+j*.382,0,.092,.041,brass)
    elif i==4:
        for j in range(4):
            box('Seat',(0,.49,(j-1.5)*.133),(1.62,.07,.12),pine)
        for s in sides:
            box('Foot',(.632*s,.238,0),(.109,.48,.463),teal)
            box('Post',(.632*s,.72,-.228),(.087,.63,.084),teal)
        for j in range(2):
            box('Back',(0,.771+j*.183,-.188),(1.62,.157,.058),wood)
    elif i==5:
        drum(0,.075,0,.32,.146,walnut)
        drum(0,.423,0,.079,.628,brass)
        drum(0,.796,0,.536,.093,wood)
        drum(0,.937,0,.079,.19,teal)
        blossom(0,1.105,.046,.126,ivory)
    elif i==6:
        box('Tray',(0,.041,0),(.891,.082,.407),walnut)
        for j in range(3):
            x = (j-1)*.242
            h = (.31,.56,.39)[j]
            drum(x,.081+h/2,0,.099,h,ivory)
            oval('Flame',(x,h+.157,0),(.036,.084,.038),honey)
    elif i==7:
        for j in range(3):
            box('Book',((j-1)*.046,.071+j*.129,0),(.627,.117,.466),(plum,teal,blue)[j])
            box('Pages',((j-1)*.046,.071+j*.129,.231),(.56,.069,.025),ivory)
        drum(0,.494,0,.121,.211,walnut)
        ring(.113,.504,0,.073,.019,brass,True)
    elif i==8:
        box('Rail',(0,.746,0),(1.79,.072,.068),wood)
        for j in range(7):
            x = (j-3)*.253
            y = .425-.149*math.cos(j*1.047-3.141)
            drum(x,(y+.746)/2,0,.009,.746-y,iron)
            drum(x,y,0,.043,.075,brass)
            oval('Bulb',(x,y-.109,0),(.074,.096,.074),honey if j%2 else pink)
    else:
        box('Crate',(0,.239,0),(1.06,.478,.649),walnut)
        for j in range(3):
            box('Slat',(0,.082+j*.164,.337),(1.1,.14,.036),pine)
        for x in sides:
            box('Brace',(x*.455,.251,.363),(.087,.513,.042),wood)
        for j in range(4):
            for k in range(3):
                oval('Fruit',((j-1.5)*.235,.528,(k-1)*.203),(.116,.123,.105),red if (j+k)%3 else sage)


selected = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
for build in (flowers,pots,poster,neon,accents):
    for index in range(10):
        name = f'decor-{build.__name__}-{index+1:02d}'
        if set(selected) - {'--models-only'} and name not in selected:
            continue
        kit['export'](kit['out'],name,lambda: build(index),join=True)
        if '--models-only' not in sys.argv:
            kit['thumbnail'](kit['images'] / f'{name}.png')
