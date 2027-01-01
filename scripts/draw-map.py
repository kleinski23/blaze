"""Draws the painted land under the valley map. Run it from the root of the repository.

It writes assets/farm/ui/map/valley.webp, the world map's land, woods and sea, and
web/workspace/assets/land.webp, the same land bare, for the Town Editor to stand models on.
Hills, ravines, roads and buildings are not painted: assets/farm/ui/town-map.js draws them from the town itself.

valley-map.npz holds the lie of the land every two map units (a map unit is 1/6.5 m, and the farm's
middle is at 200, 160): metres inside the coast, off the islands, inside the pond, from a path, the
height, and whether a deck lies there; then the buildings and trees by name and place."""
import numpy as np, random
from PIL import Image, ImageDraw, ImageFilter
HERE='scripts/'
DATA=np.load(HERE+'valley-map.npz')
K=2; W,H=1400,780
WEST=740  # map units left of the farm's middle less 200: the picture's left edge is x = -940/6.5 m
a=DATA['lay'].astype('f4')/20
# The survey covers the farm's side. The country west of it is open meadow, farther and farther inland.
more=(W*390//H)-a.shape[1]; off=np.arange(more,0,-1,dtype='f4')[None,:]*2/6.5
def beyond(i,sign): return np.repeat(a[:,:1,i],more,1)+sign*off
a=np.concatenate([np.stack([beyond(0,1),beyond(1,1),beyond(2,-1),np.full((390,more),99,'f4'),beyond(4,0),np.zeros((390,more),'f4')],-1),a],1)
def up(x): return np.asarray(Image.fromarray(x.astype('f4')).resize((W*K,H*K),Image.BICUBIC))
coast,isle,pond,path,lift,deck=[up(a[...,i]) for i in range(6)]
# The real coast is nearly straight. The drawing lets it wander by up to two metres, less by the decks.
ys=np.arange(H*K)/K-240; zz=(ys-160)/6.5; sway=1.3*np.sin(zz*.31+1)+.9*np.sin(zz*.73+2.2)+.5*np.sin(zz*1.7)
for z0,r in ((-25,5),(2.5,3.5),(12,4.5),(36,7)): sway*=1-np.exp(-((zz-z0)/r)**4)
BARE=__import__('sys').argv[1:]==['bare']  # the editor's: true to the metre, with nothing on it
if not BARE: coast=coast+sway[:,None]*np.clip(1-abs(coast)/12,0,1)
# The beach between the meadow and the sea, as `sands` in src/farm/shore.rs; the harbour at z = -25 has none.
along=zz+25; clear=np.clip(np.maximum(along-8.7,-7.9-along)/6,0,1)
sands=(clear*clear*(3-2*clear)*(3.7+.45*np.sin(zz*.21+.6)+.18*np.sin(zz*.57+2)))[:,None]
coast=coast+sands
land=np.maximum(np.maximum(coast,-isle),-99); land=np.minimum(land,np.where(pond>-3,-pond,99))
rng=np.random.default_rng(4)
def noise(s,o=4):
    t=np.zeros((H*K,W*K))
    for i in range(o):
        n=max(2,int(s*2**i)); g=Image.fromarray(rng.random((n,n)).astype('f4')).resize((W*K,H*K),Image.BICUBIC); t+=np.asarray(g)/2**i
    t-=t.min(); return t/t.max()
n1,n2=noise(6),noise(40,3)
C=lambda h: np.array([int(h[i:i+2],16) for i in (0,2,4)],float)
def mix(a,b,t): return a+(b-a)*np.clip(t,0,1)[...,None]
paper=np.ones((H*K,W*K,3))*C('e6d5ab'); paper=mix(paper,C('cdb482'),(n1-.35)*.9); paper*= (1+(n2-.5)*.07)[...,None]
wob=(n2-.5)*1.1
L=land+wob*.5
grass=mix(mix(paper,C('9da765'),.72+(n1-.5)*.7*0+0*n1),C('7f9150'),(n1-.45)*1.4)
sand=mix(paper,C('e3cb95'),np.full(n1.shape,.7))
img=mix(grass,sand,1-(L-np.where(coast>=-isle,sands,0))/1.3)
sea=mix(paper,C('6fa3a0'),.62+np.clip(-L/22,0,.3)); 
for d in (1.2,2.8,4.8):  # engraved lines off the shore
    sea=mix(sea,C('3f7478'),np.clip(1-abs(-L-d)/.17,0,1)*(.75-d*.1))
img=np.where((L>0)[...,None],img,sea)
# the court, and the piers
yy,xx=np.mgrid[0:H*K,0:W*K]; mx=(xx/K-WEST-200)/6.5; mz=(yy/K-400)/6.5
img=mix(img,C('8fa04e'),((abs(mx-8.7)<3.5)&(abs(mz-33.7)<5.4))*.8)
img=mix(img,C('8a5c33'),np.clip(deck,0,1)); img=mix(img,C('5b3a1f'),(deck>.5)*((yy%7)<1.4)*.7)
img=mix(img,C('3a2a18'),np.clip(1-abs(L)/.17,0,1)*.9)
im=Image.fromarray(np.clip(img,0,255).astype('u1')).convert('RGBA')
px=lambda x,z:((x*6.5+200+WEST)*K,(z*6.5+160+240)*K)
dr=ImageDraw.Draw(im,'RGBA')
random.seed(3)
for _ in range(900):  # short strokes of water
    x,y=random.randrange(20,W*K-40),random.randrange(20,H*K-20)
    if L[y,x]<-7 and L[y,min(W*K-1,x+16)]<-7:
        w=random.randint(5,9); dr.arc((x,y,x+w,y+5),180,360,fill=(47,96,100,110),width=1); dr.arc((x+w,y,x+2*w,y+5),180,360,fill=(47,96,100,110),width=1)
for _ in range(2600):  # tufts of grass
    x,y=random.randrange(10,W*K-10),random.randrange(10,H*K-10)
    if L[y,x]>1.6 and path[y,x]>1.6:
        dr.line((x-2,y-4,x,y),fill=(70,84,42,120)); dr.line((x+2,y-5,x,y),fill=(70,84,42,120))
def rows(x0,z0,x1,z1,step,soil,crop,dot):  # a worked field, seen as its rows
    a,b=px(x0,z0),px(x1,z1); dr.rounded_rectangle((*a,*b),10,fill=soil,outline=(92,66,38,190),width=2)
    y=a[1]+step*.7
    while y<b[1]-5:
        x=a[0]+9
        while x<b[0]-7:
            r=dot*random.uniform(.8,1.2); dr.ellipse((x-r,y-r*.8,x+r,y+r*.8),fill=tuple(int(c*random.uniform(.86,1.1)) for c in crop)); x+=dot*1.55
        y+=step
if not BARE: rows(-15.5,8,-.5,14.5,17,(150,112,70,215),(98,132,58),4.4)
if not BARE: rows(-15.5,16.5,-.5,23.5,17,(160,122,76,205),(196,164,74),4.2)
def icon(p):
    i=Image.open(p).convert('RGBA'); return i.crop(i.getbbox())
B='assets/farm/ui/build/'
things=[]
tree=[icon(B+'oak-tree.webp'),icon(B+'apple-tree.webp'),icon(B+'young-oak.webp')]
def wood(x0,z0,x1,z1,n):  # a stand of trees, clear of the lanes, the water and each other
    kept=[]
    for _ in range(n*40):
        x,z=random.uniform(x0,x1),random.uniform(z0,z1); u,v=map(int,px(x,z))
        if len(kept)==n: break
        if not(20<u<W*K-20 and 40<v<H*K-20) or L[v,u]<2.2 or path[v,u]<2.4 or lift[v,u]<-.3: continue
        if ((x-(x0+x1)/2)/(x1-x0)*2)**2+((z-(z0+z1)/2)/(z1-z0)*2)**2>1: continue
        if all((x-a)**2+((z-b)*1.5)**2>5.5 for a,b in kept): kept.append((x,z))
    things.extend((z,x,tree[random.randrange(3)],random.uniform(21,28)) for x,z in kept)
if not BARE:
 for w in ((-22,-60,-6,-42,30),(-57,-60,-26,-44,44),(-6,-60,9,-46,22),(-14,48,10,57,26),(5,6,12,24,9),(5,-20,12,-6,8),(-36,-10,-26,6,12),(50,-45,62,-35,7),(56,-6,70,6,10),(43,30,53,39,6)): wood(*w)
for z,x,i,w in sorted(things,key=lambda t:t[0]):
    w=int(w*K); i=i.resize((w,int(i.height*w/i.width)),Image.LANCZOS); cx,cy=px(x,z)
    s=Image.new('RGBA',im.size); ImageDraw.Draw(s).ellipse((cx-w*.42,cy-w*.10,cx+w*.5,cy+w*.16),fill=(50,44,24,90)); 
    b=(int(cx-w),int(cy-w*.5),int(cx+w),int(cy+w*.5)); im.alpha_composite(s.crop(b).filter(ImageFilter.GaussianBlur(3)),(max(0,b[0]),max(0,b[1])))
    im.alpha_composite(i,(max(0,int(cx-w/2)),max(0,int(cy-i.height*.86))))
# boats under sail
def boat(x,z,s,red):
    cx,cy=px(x,z); o=(58,38,28,255); d=ImageDraw.Draw(im,'RGBA')
    d.arc((cx-30*s,cy+2*s,cx+34*s,cy+18*s),10,170,fill=(232,240,232,170),width=2)
    d.polygon([(cx-26*s,cy-4*s),(cx+26*s,cy-4*s),(cx+17*s,cy+10*s),(cx-18*s,cy+10*s)],fill=(140,88,48,255),outline=o,width=2)
    d.line((cx,cy-4*s,cx,cy-56*s),fill=o,width=3)
    d.polygon([(cx+3*s,cy-54*s),(cx+3*s,cy-9*s),(cx+27*s,cy-12*s)],fill=red,outline=o,width=2)
    d.polygon([(cx-3*s,cy-46*s),(cx-3*s,cy-9*s),(cx-20*s,cy-11*s)],fill=(240,226,194,255),outline=o,width=2)
if not BARE:
 for b in ((27,-22,1.05,(178,58,44,255)),(38,16,.9,(212,150,62,255)),(33,-46,.8,(66,104,118,255)),(24,44,.85,(178,58,44,255))): boat(*b)
if BARE:
    im.convert('RGB').save('web/workspace/assets/land.webp',quality=80,method=6); raise SystemExit
# compass rose in the open sea
cx,cy=px(59,50); d=ImageDraw.Draw(im,'RGBA'); ink=(58,42,24,255); red=(154,59,31,255)
import math
d.ellipse((cx-62,cy-62,cx+62,cy+62),outline=ink,width=2); d.ellipse((cx-55,cy-55,cx+55,cy+55),outline=ink,width=1)
for j in range(8):
    t=j*math.pi/4-math.pi/2; r=(74 if j%2==0 else 44); p=(cx+math.cos(t)*r,cy+math.sin(t)*r)
    for sgn,f in ((1,red if j==0 else ink),(-1,(236,220,180,255))):
        q=(cx+math.cos(t+sgn*math.pi/4)*13,cy+math.sin(t+sgn*math.pi/4)*13); d.polygon([(cx,cy),p,q],fill=f,outline=ink)
arr=np.asarray(im.convert('RGB')).astype(float); Y,X=np.mgrid[0:H*K,0:W*K]
e=np.minimum(np.minimum(X,W*K-1-X),np.minimum(Y,H*K-1-Y))+n1*50-25
arr=mix(arr,C('7a5630'),np.clip(1-e/60,0,1)*.6); arr*= (1+(n2-.5)*.06)[...,None]
import os; os.makedirs('assets/farm/ui/map',exist_ok=True)
Image.fromarray(np.clip(arr,0,255).astype('u1')).save('assets/farm/ui/map/valley.webp',quality=84,method=6)
