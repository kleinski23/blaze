"""Draws the valley map, assets/farm/ui/map/valley.webp. Run it from the root of the repository.

valley-map.npz holds the lie of the land every two map units (a map unit is 1/6.5 m, and the farm's
middle is at 200, 160): metres inside the coast, off the islands, inside the pond, from a path, the
height, and whether a deck lies there; then the buildings and trees by name and place."""
import numpy as np, random
from PIL import Image, ImageDraw, ImageFilter
HERE='scripts/'
DATA=np.load(HERE+'valley-map.npz')
K=2; W,H=840,780
a=DATA['lay'].astype('f4')/20
def up(x): return np.asarray(Image.fromarray(x.astype('f4')).resize((W*K,H*K),Image.BICUBIC))
coast,isle,pond,path,lift,deck=[up(a[...,i]) for i in range(6)]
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
img=mix(grass,sand,1-(L/1.3))
sea=mix(paper,C('6fa3a0'),.62+np.clip(-L/22,0,.3)); 
for d in (1.2,2.8,4.8):  # engraved lines off the shore
    sea=mix(sea,C('3f7478'),np.clip(1-abs(-L-d)/.17,0,1)*(.75-d*.1))
img=np.where((L>0)[...,None],img,sea)
# hills: light from the north-west, and hachures of ink on the steep
gy,gx=np.gradient(up(a[...,4])); sh=np.clip((gx+gy)*9,-1,1)
img=mix(img,C('57633a'),np.where(L>0,np.clip(sh,0,1)*.6,0)); img=mix(img,C('d9d49a'),np.where(L>0,np.clip(-sh,0,1)*.55,0))
low=np.clip(-lift/1.5,0,1)*(L>0); img=mix(img,C('6d6a45'),low*.6)
# paths
P=path+wob*.18; on=(L>-.3)
img=mix(img,C('7a5a34'),np.clip(1-abs(P-.95)/.16,0,1)*on*.75); img=mix(img,C('e2c48d'),np.clip((.93-P)/.12,0,1)*on)
img=mix(img,C('8a5c33'),np.clip(deck,0,1)); 
yy=np.arange(H*K)[:,None]; img=mix(img,C('5b3a1f'),(deck>.5)*((yy%7)<1.4)*.7)
img=mix(img,C('3a2a18'),np.clip(1-abs(L)/.17,0,1)*.9)
im=Image.fromarray(np.clip(img,0,255).astype('u1')).convert('RGBA')
px=lambda x,z:((x*6.5+200+180)*K,(z*6.5+160+240)*K)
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
def icon(p):
    i=Image.open(p).convert('RGBA'); return i.crop(i.getbbox())
B='assets/farm/ui/build/'
things=[]
tree=[icon(B+'oak-tree.webp'),icon(B+'apple-tree.webp'),icon(B+'young-oak.webp')]
def lighthouse():
    i=Image.new('RGBA',(120,240)); d=ImageDraw.Draw(i); o=(58,38,28,255)
    d.polygon([(28,232),(92,232),(78,70),(42,70)],fill=(238,226,200,255),outline=o,width=4)
    for t in (0,2):
        y0,y1=232-t*54,232-t*54-54; f=lambda y:28+(232-y)*14/162
        d.polygon([(f(y0),y0),(120-f(y0),y0),(120-f(y1),y1),(f(y1),y1)],fill=(178,58,44,255),outline=o)
    d.rectangle((34,60,86,72),fill=(90,60,44,255)); d.rectangle((44,32,76,60),fill=(255,214,112,255),outline=o,width=4); d.polygon([(38,32),(82,32),(60,6)],fill=(178,58,44,255),outline=o); return i
for l in str(DATA['places']).splitlines():
    k,n,x,z=l.split(); x,z=float(x),float(z)
    if k=='T': things.append((z,x,tree[int(n)%3],30))
    elif k=='B': things.append((z,x,icon(B+n+'.webp'),46))
    else:
        pick={'Farmhouse':(icon(HERE+'valley-map-farmhouse.png'),50),'Water-tower':(icon(HERE+'valley-map-tower.png'),34),'Lighthouse':(lighthouse(),24),'Campfire':(icon(B+'fire-pit.webp'),24),'Fountain':(icon(B+'stone-fountain.webp'),30),'Greenhouse':(icon(B+'greenhouse-4x4.webp'),44),'Nursery':(icon(B+'florist.webp'),40),'Drying-station':(icon(B+'tool-house.webp'),38),'Chicken-coop':(icon(B+'cabin.webp'),34),'Farm-stand':(icon(B+'general-store.webp'),38)}.get(n)
        if pick: things.append((z,x,*pick))
for z,x,i,w in sorted(things,key=lambda t:t[0]):
    w=int(w*K); i=i.resize((w,int(i.height*w/i.width)),Image.LANCZOS); cx,cy=px(x,z)
    s=Image.new('RGBA',im.size); ImageDraw.Draw(s).ellipse((cx-w*.42,cy-w*.10,cx+w*.5,cy+w*.16),fill=(50,44,24,90)); 
    b=(int(cx-w),int(cy-w*.5),int(cx+w),int(cy+w*.5)); im.alpha_composite(s.crop(b).filter(ImageFilter.GaussianBlur(3)),(max(0,b[0]),max(0,b[1])))
    im.alpha_composite(i,(max(0,int(cx-w/2)),max(0,int(cy-i.height*.86))))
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
