"""The first, low-poly camp power pieces. `model-camp.py` makes them now: running this undoes that.

Uses only Python's standard library for GLB; Pillow is needed for WebP icons.
Coordinates are metres, Y up, with the same warm wood/teal palette as the camp.
"""
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PALETTE = ['8A5A3C', '5E3E30', '4C8494', 'E3D5A8', 'D9A276', 'FFC05A', 'E78332']


def build(name, boxes):
    data = bytearray()
    views, accessors, primitives = [], [], []
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4),
             (3, 7, 6, 2), (0, 4, 7, 3), (1, 2, 6, 5)]
    triangles = []

    def attribute(values, kind, width):
        offset = len(data)
        flat = [v for row in values for v in row]
        data.extend(struct.pack('<' + 'f' * len(flat), *flat))
        views.append({'buffer': 0, 'byteOffset': offset, 'byteLength': len(data) - offset})
        item = {'bufferView': len(views) - 1, 'componentType': 5126,
                'count': len(values), 'type': kind}
        if kind == 'VEC3':
            item.update(min=[min(v[i] for v in values) for i in range(width)],
                        max=[max(v[i] for v in values) for i in range(width)])
        accessors.append(item)
        return len(accessors) - 1

    for center, size, color in boxes:
        x, y, z = center
        w, h, d = [v / 2 for v in size]
        corners = [(x-w,y-h,z-d),(x+w,y-h,z-d),(x+w,y+h,z-d),(x-w,y+h,z-d),
                   (x-w,y-h,z+d),(x+w,y-h,z+d),(x+w,y+h,z+d),(x-w,y+h,z+d)]
        positions, normals = [], []
        for face in faces:
            a,b,c = [corners[i] for i in face[:3]]
            u,v = [b[i]-a[i] for i in range(3)], [c[i]-a[i] for i in range(3)]
            n = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]]
            length = math.sqrt(sum(q*q for q in n))
            n = [q/length for q in n]
            for indices in [(0,1,2),(0,2,3)]:
                tri = [corners[face[i]] for i in indices]
                positions.extend(tri)
                normals.extend([n]*3)
                triangles.append((tri, color, n))
        primitives.append({'attributes': {'POSITION': attribute(positions,'VEC3',3),
                                           'NORMAL': attribute(normals,'VEC3',3)}, 'material': color})
    materials = []
    for color in PALETTE:
        srgb = [int(color[i:i+2],16)/255 for i in (0,2,4)]
        rgb = [c/12.92 if c <= .04045 else ((c+.055)/1.055)**2.4 for c in srgb]
        materials.append({'pbrMetallicRoughness': {'baseColorFactor': rgb+[1],
                                                  'metallicFactor': 0, 'roughnessFactor': .85}})
        if name == 'torch-post' and color in ('FFC05A', 'E78332'):
            materials[-1]['emissiveFactor'] = rgb
    doc = {'asset': {'version':'2.0','generator':'Blaze camp power'}, 'scene':0,
           'scenes':[{'nodes':[0]}], 'nodes':[{'mesh':0,'name':name}],
           'meshes':[{'primitives':primitives}], 'materials':materials,
           'buffers':[{'byteLength':len(data)}], 'bufferViews':views,'accessors':accessors}
    js = json.dumps(doc,separators=(',',':')).encode()
    js += b' ' * (-len(js)%4)
    data += b'\0' * (-len(data)%4)
    glb = struct.pack('<4sII',b'glTF',2,12+8+len(js)+8+len(data))
    glb += struct.pack('<I4s',len(js),b'JSON')+js+struct.pack('<I4s',len(data),b'BIN\0')+data
    target = ROOT/'assets/farm/camp'/f'{name}.glb'
    target.write_bytes(glb)
    from PIL import Image, ImageDraw
    image = Image.new('RGBA',(256,256))
    draw = ImageDraw.Draw(image)
    def project(p):
        return ((p[0]-p[2])*.707, (p[0]+p[2])*.35-p[1])
    projected = [project(p) for tri,_,_ in triangles for p in tri]
    lo = [min(p[i] for p in projected) for i in range(2)]
    hi = [max(p[i] for p in projected) for i in range(2)]
    scale = 220/max(hi[i]-lo[i] for i in range(2))
    for tri, color, normal in sorted(triangles,key=lambda t:sum(p[0]+p[2]+p[1]*.2 for p in t[0])):
        points = [((project(p)[0]-(lo[0]+hi[0])/2)*scale+128,
                   (project(p)[1]-(lo[1]+hi[1])/2)*scale+128) for p in tri]
        shade = .75+.25*max(0,normal[1])+.1*normal[0]
        rgb = tuple(min(255,int(int(PALETTE[color][i:i+2],16)*shade)) for i in (0,2,4))
        draw.polygon(points,fill=rgb+(255,))
    image.resize((128,128),Image.Resampling.LANCZOS).save(ROOT/'assets/farm/ui/build'/f'{name}.webp',lossless=True)


if __name__ == '__main__':
    build('solar-controller', [
        ((0,.06,0),(.6,.12,.45),1), ((0,.44,0),(.12,.76,.12),0),
        ((0,.59,.06),(.46,.46,.2),2), ((0,.65,.17),(.33,.18,.025),1),
        ((-.1,.65,.19),(.07,.08,.025),5), ((.04,.65,.19),(.13,.04,.025),3),
        ((-.12,.44,.17),(.04,.07,.035),6), ((.12,.44,.17),(.04,.07,.035),1),
        ((-.12,.3,.12),(.025,.25,.025),6), ((.12,.3,.12),(.025,.25,.025),1)])
    build('torch-post', [
        ((0,.07,0),(.38,.14,.38),1), ((0,.89,0),(.13,1.65,.13),0),
        ((0,1.7,0),(.3,.11,.3),1), ((0,1.81,0),(.23,.18,.23),4),
        ((0,1.96,0),(.16,.22,.16),6), ((0,2.08,0),(.09,.18,.09),5),
        ((0,1.36,0),(.17,.06,.17),4)])

    build('solar-path-light', [
        ((0,.06,0),(.36,.12,.36),1), ((0,.78,0),(.1,1.45,.1),0),
        ((0,1.5,0),(.18,.12,.18),2), ((0,1.64,0),(.42,.18,.26),2),
        ((0,1.63,.14),(.32,.1,.025),3), ((0,1.76,0),(.48,.05,.32),1)])
