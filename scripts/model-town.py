"""Build the southern village with Blender -b --factory-startup -P scripts/model-town.py."""
import math
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Vector

base = runpy.run_path(str(Path(__file__).with_name("model-buildings.py")))
Kit, material, assets = (base[key] for key in ("Kit", "material", "assets"))


def shell(k, width, height, finish):
    half = width / 2
    k.block((0, height / 2, 0), (width, height, 2.26), finish, 0.045)
    k.footing(-half, half, -1.13, 1.13, 0.27)
    for side in (-1, 1):
        for end in (-1, 1):
            k.block((side * half, height / 2, end * 1.13), (0.125, height, 0.125), k.timber)
        k.block((0, height - 0.06, side * 1.14), (width + 0.16, 0.14, 0.13), k.timber)
    k.window(half + 0.02, 1.12, -0.1, 0.66, 0.68, yaw_side=True)


def roof(k, width, height, rise, tiles, cross=False):
    half, depth = (1.13, width / 2) if cross else (width / 2, 1.13)

    start = len(k.c.points)
    for z in (-depth, depth):
        k.gable_wall(0, half, height, height + rise, z, k.plaster)
        k.block((0, height + rise * 0.46, z), (0.11, rise, 0.18), k.timber)
    k.gable_roof(0, height - 0.13, height + rise + 0.08, half + 0.28,
                 -depth - 0.26, depth + 0.33, tiles, 6, 0.34)
    if cross:
        k.c.points[start:] = [(-y, x, z) for x, y, z in k.c.points[start:]]


def stack(k, x, base):
    for row in range(6):
        k.block((x, base + row * 0.16, -0.54), (0.39, 0.16, 0.42), k.stone, 0.025)
    k.block((x, base + 0.92, -0.54), (0.52, 0.12, 0.53), k.stone[3])
    k.lathe((x, base + 0.96, -0.54), [(0, 0.12), (0.24, 0.095)], k.clay, 9)


def entry(k, x, paint):
    k.door(x, 1.19, 0.74, 1.58, paint, 0.16)
    k.block((x, 0.06, 1.43), (1.12, 0.13, 0.45), k.stone, 0.04)
    k.lantern(x + 0.65, 1.43, 1.29)


def railing(k, x, y, width):
    count = round(width / 0.19)
    for i in range(count + 1):
        k.block((x - width / 2 + width * i / count, y + 0.26, 1.69),
                (0.049, 0.52, 0.05), k.cream, 0.008)
    k.block((x, y + 0.53, 1.69), (width + 0.09, 0.07, 0.08), k.timber)


def log(k, a, b):
    """A round log with its sawn ends showing, paler than its bark."""
    k.rod(a, b, 0.092 + k.rng.uniform(-0.006, 0.006), k.bark, 12)
    a, b = Vector(a), Vector(b)
    along = (b - a).normalized() * 0.012
    for end, way in ((a, -along), (b, along)):
        k.rod(end, end + way, 0.079, k.plank, 12)
        k.rod(end + way, end + way * 1.6, 0.045, k.timber[2], 10)


def cabin(k):
    k.bark = [material(f"Log bark {i}", c) for i, c in enumerate(("8A5836", "7C4D2F", "96633F"))]
    shell(k, 3.1, 1.96, k.timber[1])
    for i in range(11):
        y = 0.26 + i * 0.157
        tip = 1.65 + (i % 2) * 0.09
        log(k, (-tip, y, 1.13), (tip, y, 1.13))
        log(k, (1.55, y, -1.24), (1.55, y, 1.35 - (i % 2) * 0.13))
    roof(k, 3.1, 1.96, 1.26, k.tile)
    stack(k, -1.12, 2.37)
    k.door(-0.58, 1.27, 0.73, 1.62, k.red, 0.18)
    k.window(0.78, 1.13, 1.24, 0.71, 0.62, shutters=False)
    k.block((0, 0.09, 1.49), (3.36, 0.18, 0.75), k.plank)
    railing(k, 0.88, 0.18, 1.25)
    k.barrel(-1.35, 1.54)


def cottage(k):
    shell(k, 3.36, 1.96, material("Butter plaster", "E3AC60"))
    roof(k, 3.36, 1.96, 1.02, k.red, cross=True)
    stack(k, 1.27, 2.53)
    entry(k, 0, k.teal)
    for side in (-1, 1):
        k.window(side * 1.12, 1.11, 1.15, 0.5, 0.58, shutters=False)
        k.pot(side * 0.78, 1.42, 1.14)
    k.gable_roof(0, 1.82, 2.2, 0.73, 1.02, 1.75, k.tile, 3, 0.23)


def townhouse(k, inn=False):
    width = 3.94 if inn else 2.96
    skin = material("Limewash", "F3DCAF" if inn else "91B4B0")
    shell(k, width, 3.84, skin)
    roof(k, width, 3.84, 1.12, k.red, cross=inn)
    entry(k, 0 if inn else -0.71, k.red if inn else k.teal)
    for x in ([-1.21, 1.21] if inn else [0.77]):
        k.window(x, 1.15, 1.15, 0.72, 0.78, shutters=inn)
    k.window(width / 2 + 0.02, 2.95, 0, 0.65, 0.75, yaw_side=True)
    k.block((0, 2.01, 1.15), (width + 0.19, 0.18, 0.19), k.timber)
    for x in ([-1.28, 0, 1.28] if inn else [-0.72, 0.72]):
        k.window(x, 2.93, 1.15, 0.62, 0.86, shutters=not inn, box=not inn)
    if inn:
        k.block((0, 2.03, 1.46), (4.12, 0.14, 0.72), k.plank)
        railing(k, 0, 2.07, 3.85)
        for x in (-1.91, 1.91):
            k.block((x, 1.07, 1.63), (0.14, 2.14, 0.14), k.timber)
            k.barrel(x * 0.8, 1.48, 1.2)
        stack(k, 1.39, 4.38)
    else:
        k.gable_roof(-0.71, 1.84, 2.22, 0.74, 1.1, 1.74, k.tile, 3, 0.24)
        k.pot(0.35, 1.52, 1.2)


def boathouse(k):
    shell(k, 3.52, 2.3, k.teal[1])
    roof(k, 3.52, 2.3, 1.24, k.red)
    for i in range(10):
        x = (i - 4.5) * 0.205
        k.block((x, 1.02, 1.2), (0.201, 1.93, 0.11), k.plank)
    for side in (-1, 1):
        x = side * 0.51
        for y in (0.29, 1.8):
            k.block((x, y, 1.28), (1.0, 0.11, 0.09), k.timber)
        k.block((x, 1.04, 1.28), (0.1, 1.72, 0.07), k.timber, roll=side * 0.52)
        k.lantern(side * 1.34, 1.62, 1.31)
    k.window(0, 2.71, 1.21, 0.48, 0.42, shutters=False, box=False)
    k.barrel(-1.38, 1.4, 1.3)
    for i in range(12):
        a, b = i * math.tau / 12, (i + 1) * math.tau / 12
        k.rod((1.4 + 0.24 * math.cos(a), 1 + 0.24 * math.sin(a), 1.24),
              (1.4 + 0.24 * math.cos(b), 1 + 0.24 * math.sin(b), 1.24),
              0.063, k.red[0] if i % 3 else k.cream)


def hall(k):
    shell(k, 4.08, 2.75, k.plaster[2])
    roof(k, 4.08, 2.75, 1.32, k.tile)
    k.door(0, 1.21, 0.99, 2.1, k.teal, 0.31)
    for side in (-1, 1):
        k.window(side * 1.36, 1.51, 1.15, 0.65, 1.26, shutters=False)
        k.lantern(side * 0.81, 1.79, 1.32)
    for i in range(3):
        k.block((0, 0.05 + i * 0.1, 1.74 - i * 0.2), (2.32 - 0.28 * i, 0.1, 0.25), k.stone)
    for depth, radius, paint in [(1.24, 0.5, k.timber), (1.29, 0.45, k.brass), (1.31, 0.4, k.cream)]:
        k.rod((0, 3.26, depth - 0.09), (0, 3.26, depth), radius, paint, 24)
    for i in range(12):
        a = i * math.tau / 12
        k.blob((0.34 * math.sin(a), 3.26 + 0.34 * math.cos(a), 1.32), (0.026,) * 3, k.iron, 1)
    for x, y in [(-0.19, 3.37), (0.23, 3.44)]:
        k.rod((0, 3.26, 1.34), (x, y, 1.34), 0.024, k.iron)


def fountain(k):
    water = material("Spring water", "57AEA7", 0.22)
    k.lathe((0, 0, 0), [(0, 1.25), (0.13, 1.25), (0.2, 1.08)], k.stone, 16)
    k.lathe((0, 0.2, 0), [(0, 1.03), (0.16, 1.03)], water, 24)
    for i in range(20):
        a = i * math.tau / 20
        k.block((1.07 * math.sin(a), 0.32, 1.07 * math.cos(a)),
                (0.34, 0.33, 0.21), k.stone, 0.04, yaw=a)
    k.lathe((0, 0.32, 0), [(0, 0.35), (0.15, 0.22), (0.55, 0.14),
                            (0.73, 0.61), (0.86, 0.62)], k.stone[3], 16)
    k.lathe((0, 1.18, 0), [(0, 0.55), (0.025, 0.55)], water, 20)
    k.blob((0, 1.29, 0), (0.13, 0.17, 0.13), k.brass)
    for i in range(6):
        a = i * math.tau / 6
        k.path([(r * math.sin(a), y, r * math.cos(a)) for r, y in
                [(0.5, 1.2), (0.65, 1.19), (0.74, 1.09), (0.84, 0.81), (0.9, 0.35)]],
               [0.044, 0.05, 0.039, 0.032, 0.027], water)


def slate(k):
    return [material("Slate " + c, c) for c in ("38445B", "48546D", "536078")]


def wing(k, x, half, height, rise, paint, tiles, front=1.13, back=-1.13):
    k.block((x, height / 2, (front + back) / 2), (2 * half, height, front - back), paint, 0.055)
    k.footing(x - half, x + half, back, front, 0.26)
    for z in (back, front):
        k.gable_wall(x, half, height, height + rise, z, paint)
        k.block((x, height, z), (2 * half, 0.12, 0.17), k.timber)
        for side in (-1, 1):
            k.block((x + half * side, height / 2, z), (0.12, height, 0.13), k.timber)
            k.rod((x + half * side, height, z + 0.06),
                  (x + half * side * 0.44, height + rise * 0.53, z + 0.06), 0.055, k.timber)
    k.gable_roof(x, height - 0.1, height + rise + 0.1, half + 0.2, back - 0.2, front + 0.22, tiles)


def hip(k, height, tiles, half=2.16, depth=1.38, clip=0.14):
    # Overlapping courses follow the clipped corners up to the ridge.
    def ring(t):
        w, d = half - t, depth - t
        c = clip * (1 - t)
        return [base["P"](x, height + t, z) for x, z in
                [(-w+0.1,d), (w-c,d), (w,d-c), (w,-d+0.1), (w-0.1,-d), (-w+0.1,-d), (-w,-d+0.1), (-w,d-0.1)]]
    rows = 9
    for i in range(rows):
        low, high = ring(i / rows), ring((i + 1) / rows + 0.02)
        for j in range(8):
            a, b, c, d = low[j-1], low[j], high[j-1], high[j]
            count = max(1, round((a-b).length / 0.27))
            # The lower edge of each stands proud of the course below it.
            out = (b - a).cross(c - a).normalized()
            out *= math.copysign(1, out.z)
            cuts = [n / count for n in range(count + 1)]
            if i % 2 and count > 1:
                cuts = [0, *((n + 0.5) / count for n in range(count)), 1]
            for u, v in zip(cuts, cuts[1:]):
                gap = min(0.006 / max((a-b).length, 0.01), (v - u) * 0.2)
                proud = k.rng.uniform(0.045, 0.068) if (a-b).length > 0.5 else 0.055
                top = [a.lerp(b,u+gap) + out*proud, a.lerp(b,v-gap) + out*proud,
                       c.lerp(d,v-gap) + out*0.012, c.lerp(d,u+gap) + out*0.012]
                bottom = [p - base["P"](0, 0.11, 0) for p in top]
                k.solid([top, bottom] + [[top[q-1], top[q], bottom[q], bottom[q-1]]
                                        for q in range(4)], k.pick(tiles))
    k.block((0, height + 0.96, 0), (2*half-1.93, 0.14, 2*depth-1.93), tiles)


def round_roof(k, x, y, z, radius, height, tiles, dome=False):
    def profile(t):
        return radius * (math.sqrt(1 - t*t) if dome else (1-t)**1.35) + 0.035
    for i in range(7):
        a, b = i/7, (i+1)/7
        k.lathe((x, y, z), [(height*a-0.06, profile(a)), (height*a, profile(a)),
                            (height*b, profile(b))], k.pick(tiles), 16)
    for i in range(16):
        a = math.tau*i/16
        k.path([(x+profile(j/7)*math.cos(a), y+height*j/7, z+profile(j/7)*math.sin(a))
                for j in range(8)], [0.018]*8, k.brass if dome else tiles[0])
    k.blob((x,y+height,z), (0.09,)*3, k.brass)


def dial(k, x, y, z, r, face, rim):
    k.rod((x,y,z-0.1), (x,y,z), r, rim, 24)
    k.rod((x,y,z), (x,y,z+0.02), r*0.86, face, 24)


def tower(k, x, church):
    paint = k.cream if church else k.stone
    h = 3.05
    k.block((x,h/2,0.72), (1.02,h,1.03), paint)
    for i in range(10):
        for side in (-1,1):
            k.block((x+side*0.42,0.15+i*0.3,1.24), (0.2+i%2*0.08,0.29,0.1), k.stone)
    for y in (h,h+0.92):
        k.block((x,y,0.72), (1.21,0.14,1.2), paint)
    for dx in (-0.44,0.44):
        for z in (0.28,1.16):
            k.block((x+dx,h+0.45,z), (0.18,0.91,0.18), paint)
    k.lathe((x,h,0.72), [(0.22,0.27),(0.29,0.26),(0.38,0.19),(0.71,0.14),(0.86,0.05)], k.brass)
    k.blob((x,h+0.18,0.72), (0.075,)*3, k.brass)
    if church:
        round_roof(k,x,4.03,0.72,0.8,1.46,slate(k))
        k.rod((x,5.5,0.72),(x,6,0.72),0.04,k.brass)
        k.rod((x-0.17,5.83,0.72),(x+0.17,5.83,0.72),0.04,k.brass)
    else:
        k.lathe((x,4,0.72), [(0,0.99),(0.07,0.99),(0.79,0.05)], slate(k), 4, math.pi/4)
        dial(k,x,2.54,1.32,0.38,k.cream,k.brass)
        for i in range(12):
            a = i*math.pi/6
            k.rod((x+0.25*math.cos(a),2.54+0.25*math.sin(a),1.36),
                  (x+0.3*math.cos(a),2.54+0.3*math.sin(a),1.36),0.013,k.iron)
        for dx in (-0.13,0.18):
            k.rod((x,2.54,1.36),(x+dx,2.68,1.36),0.022,k.iron)


def church(k):
    shell(k,3.82,2.22,k.cream)
    start = len(k.c.points)
    k.gable_roof(0,2.12,3.45,1.18,-2.1,2.1,slate(k))
    for z in (-1.91,1.91):
        k.gable_wall(0,1.13,2.22,3.4,z,k.cream)
    k.c.points[start:] = [(-y,x,z) for x,y,z in k.c.points[start:]]
    wing(k,0,0.99,2.86,1.14,k.cream,slate(k),1.24)
    tower(k,-1.44,True)
    k.door(0,1.31,0.92,1.76,k.red,0.18)
    k.block((0,0.09,1.53),(1.47,0.18,0.49),k.stone)
    dial(k,0,2.66,1.37,0.49,k.glass,k.brass)
    for i in range(8):
        a = i*math.pi/4
        k.rod((0,2.66,1.41),(0.42*math.cos(a),2.66+0.42*math.sin(a),1.41),0.026,k.clay)
    for x in (-0.83,0.83):
        k.lantern(x,1.42,1.43)
        k.pot(x,1.53)
    k.window(1.48,1.29,1.16,0.46,1.25,False,False)
    k.creeper([(-1.77,0.1,1.34),(-1.18,1.6,1.34),(-0.92,2.62,1.34)],(0,0,1),bloom=1)


def police(k):
    shell(k,3.78,2.37,material("Bluestone","798399"))
    hip(k,2.35,slate(k),depth=1.21)
    tower(k,1.36,False)
    entry(k,0,k.iron)
    k.window(-1.31,1.22,1.16,0.61,0.97,False,False)
    k.window(1.36,1.22,1.33,0.49,0.88,False,False)
    porch(k,0,slate(k))
    k.block((0,2.31,1.71),(0.32,0.32,0.07),k.brass,0.05,roll=math.pi/4)
    for i in range(5):
        a = i*math.tau/5
        k.rod((0,2.31,1.76),(0.14*math.sin(a),2.31+0.14*math.cos(a),1.76),0.026,k.cream)
    for x in (-1.77,1.74):
        k.pot(x,1.53,1.34)


def porch(k,x,tiles):
    k.gable_wall(x,0.87,2,2.75,1.63,k.timber)
    k.gable_roof(x,1.94,2.8,0.99,0.71,1.82,tiles,4)
    for dx in (-0.77,0.77):
        k.block((x+dx,1,1.61),(0.13,2,0.13),k.timber)
        k.block((x+dx,0.2,1.61),(0.26,0.4,0.26),k.stone)
        k.lantern(x+dx,1.5,1.73)


def museum(k):
    sand = material("Sandstone", "DBB281")
    # One and a half cottage frontages, with the same depth and street entrance.
    shell(k, 5.04, 2.94, sand)
    for y, width, height, paint in [(0.37, 5.17, 0.14, k.stone),
                                    (2.77, 5.26, 0.12, k.cream),
                                    (2.96, 5.42, 0.19, sand)]:
        k.block((0, y, 0), (width, height, 2.52), paint)
    hip(k, 3.06, k.tile, 2.79, 1.39)

    # Recessed window bays between the corner piers and portico.
    for side in (-1, 1):
        for x in (1.55, 2.44):
            k.block((side*x, 1.54, 1.17), (0.17, 2.4, 0.18), k.cream)
            for y in (0.52, 2.61):
                k.block((side*x, y, 1.18), (0.25, 0.21, 0.25), sand)
        x = side * 1.99
        k.window(x, 1.39, 1.16, 0.59, 1.26, False, False)
        dial(k, x, 2.22, 1.26, 0.29, k.glass, k.brass)
        for angle in (0, math.pi/3, -math.pi/3):
            dx, dy = 0.24*math.cos(angle), 0.24*math.sin(angle)
            k.rod((x-dx, 2.22-dy, 1.3), (x+dx, 2.22+dy, 1.3), 0.019, k.timber)
        k.pot(side*1.65, 1.49, 1.28)
        k.lantern(side*0.87, 1.78, 1.34)

    # A ring of lit clerestory windows below the copper dome.
    k.lathe((0, 3.27, 0), [(0, 1.2), (0.79, 1.2), (0.88, 1.29)], sand, 32)
    for i in range(16):
        a = i*math.pi/8
        x, z = 1.19*math.cos(a), 1.19*math.sin(a)
        k.rod((x, 3.61, z), (x, 3.95, z), 0.109, k.glass, 10)
    k.lathe((0, 4.1, 0), [(0, 1.34), (0.1, 1.34)], k.brass, 32)
    round_roof(k, 0, 4.2, 0, 1.29, 0.99, k.tile, True)
    k.lathe((0, 5.17, 0), [(0, 0.19), (0.12, 0.09)], k.brass)
    k.blob((0, 5.39, 0), (0.14,)*3, k.brass, lumps=0)

    k.door(0, 1.19, 1.08, 1.96, k.iron)
    for i in range(3):
        k.block((0, 0.05+i*0.1, 1.4), (2.96-0.14*i, 0.1, 0.87-0.19*i), sand)
    for x in (-1.32, -0.89, 0.89, 1.32):
        k.lathe((x, 0, 1.54), [(0, 0.19), (0.48, 0.19), (0.57, 0.14),
                               (2.42, 0.116), (2.5, 0.19), (2.61, 0.19)], k.cream)
    k.block((0, 2.76, 1.42), (3.32, 0.36, 0.89), sand)
    k.gable_wall(0, 1.64, 2.94, 3.77, 1.73, sand)
    k.gable_roof(0, 2.91, 3.84, 1.74, 0.69, 1.87, [k.cream], 4)
    dial(k, 0, 3.31, 1.88, 0.4, k.clay, k.brass)
    for i in range(30):
        r = 0.03+i*0.01
        k.blob((r*math.cos(i*0.34), 3.31+r*math.sin(i*0.34), 1.92),
               (0.043+i*0.001,)*3, k.cream, 1)


def mayor(k):
    shell(k,3.67,3.61,k.plaster)
    hip(k,3.59,k.red)
    stack(k,-1.49,3.94)
    entry(k,0.3,k.red)
    k.block((0,1.99,1.15),(3.8,0.15,0.16),k.stone)
    for x in (-1.36,-0.47,0.39):
        k.window(x,2.84,1.17,0.51,0.81,False)
    k.window(-0.99,1.16,1.16,0.78,0.88,False)
    k.lathe((1.34,0,0.89),[(0,0.65),(0.25,0.65),(0.3,0.6),(1.95,0.6),
                            (2.1,0.66),(2.14,0.6),(3.78,0.6),(3.89,0.67)], [k.stone[1],k.cream,k.plaster[0],k.stone[1],k.cream,k.plaster[0],k.stone[1]])
    for y in (1.13,2.89):
        k.window(1.34,y,1.49,0.42,0.71,False)
        k.window(1.95,y,0.89,0.42,0.71,False,False,True)
    round_roof(k,1.34,3.86,0.89,0.77,1.09,k.red)
    k.rod((1.34,4.93,0.89),(1.34,5.64,0.89),0.024,k.brass)
    for i in range(6):
        k.block((1.4+i*0.11,5.43-i*0.011,0.89+0.06*math.sin(i)),(0.13,0.31,0.055),k.red[1])
    k.lathe((-1.16,0,0.93),[(0,0.91),(0.21,0.91)],k.stone)
    k.lathe((-1.16,2,0.93),[(0,0.98),(0.08,0.98),(0.4,0.56)],k.red)
    arc = [(-1.16+0.81*math.cos(i*math.pi/16),0.93+0.81*math.sin(i*math.pi/16)) for i in range(17)]
    for i,(x,z) in enumerate(arc):
        k.rod((x,0.2,z),(x,2 if i%4==0 else 0.62,z),0.055 if i%4==0 else 0.027,k.cream)
    k.path([(x,0.62,z) for x,z in arc],[0.044]*17,k.cream)
    for x in (-1.55,-1.31,-0.98,-0.75):
        k.creeper([(x,2.21,1.8),(x,1.75+k.rng.random()*0.26,1.82)],(0,0,1),bloom=2)


def hospital(k):
    wing(k,-0.42,1.47,2.6,1.37,k.cream,k.tile)
    entry(k,-0.42,k.teal)
    porch(k,-0.42,k.tile)
    for x in (-1.48,0.64):
        k.window(x,1.08,1.17,0.41,0.83,False)
    for w,h in ((0.61,0.19),(0.19,0.61)):
        k.block((-0.42,3.12,1.23),(w,h,0.11),k.tile[0])
    k.lathe((1.31,0,0.65),[(0,0.8),(0.52,0.8),(0.54,0.76),(1.87,0.76)], [k.stone[1],k.brass,k.glass])
    for i in range(16):
        a = math.pi*i/8
        x,z = 1.31+0.76*math.cos(a),0.65+0.76*math.sin(a)
        k.rod((x,0.51,z),(x,1.89,z),0.029,k.timber)
    for i in range(9):
        a = i*math.pi/8
        x,z = 1.31+0.77*math.cos(a),0.65+0.77*math.sin(a)
        k.blob((x,0.71,z),(0.09,0.19+0.1*(i%3),0.09),k.leaf,1)
    for y in (1.39,1.86):
        k.lathe((1.31,y,0.65),[(0,0.79),(0.06,0.79)],k.timber,16)
    round_roof(k,1.31,1.92,0.65,0.8,0.7,slate(k),True)
    for x in (1.13,1.56,1.89,-1.67):
        k.pot(x,1.48)


def awning(k,x,z,width,red):
    for i in range(11):
        cloth = k.red[0] if red and i%2==0 else k.cream
        at = x+width*(i-5)/11
        k.block((at,1.88,z+0.31),(width/11+0.005,0.077,0.77),cloth,pitch=0.41)
        k.block((at,1.66,z+0.65),(width/11,0.19,0.085),cloth,0.04)


def produce(k,x,bread=False):
    k.block((x,0.27,1.48),(0.61,0.54,0.48),k.plank)
    for y in (0.08,0.48):
        k.block((x,y,1.72),(0.64,0.08,0.04),k.timber)
    kind = k.pick([k.red[0], k.leaf[1], k.bloom[3]])
    for i in range(9 if bread else 16):
        across = 3 if bread else 4
        k.blob((x+(0.18 if bread else 0.135)*(i%across-(across-1)/2),0.56+k.rng.random()*0.06,1.31+i//across*(0.15 if bread else 0.115)),
               (0.08,0.09,0.17) if bread else (0.069,0.067,0.069),k.plank if bread else kind,2,0.05)


def store(k):
    ochre = material("Ochre","DCA356")
    footprint = [(-1.92,1.13),(0.56,1.13),(1.92,-0.23),(1.92,-1.13),(-1.92,-1.13)]
    for lower, upper, paint in [(0,0.26,k.stone[1]),(0.26,2.19,ochre),(2.19,2.31,k.timber[0]),(2.31,2.5,ochre)]:
        low, high = [[base["P"](x,y,z) for x,z in footprint] for y in (lower,upper)]
        k.solid([low,high]+[[low[i-1],low[i],high[i],high[i-1]] for i in range(5)],paint)
    hip(k,2.55,k.red,2.15,1.41,1.59)
    stack(k,-1.39,2.87)
    start = len(k.c.points)
    entry(k,0,k.red)
    k.c.points[start:] = [(0.43+(x-y)*0.707, 0.36+(x+y)*0.707,z) for x,y,z in k.c.points[start:]]
    k.window(-0.75,1.04,1.16,1.92,0.94,False,False)
    awning(k,-0.75,1.13,2.41,True)
    for x in (-1.55,-0.87,-0.18):
        produce(k,x)
    start = len(k.c.points)
    k.window(0,1.04,1.16,0.94,0.94,False,False)
    awning(k,0,1.13,1.34,True)
    k.c.points[start:] = [(-y+0.79,x+0.68,z) for x,y,z in k.c.points[start:]]


def hearth(k,x,oven):
    brick = k.red if oven else k.stone
    k.block((x,0.52,0.89),(1.07,1.04,0.96),brick)
    k.lathe((x,0.88,0.89),[(0,0.59),(0.38,0.55),(0.62,0.43),(0.79,0.26),
                            (2 if oven else 3.27,0.21)],brick,12 if oven else 6)
    k.block((x,2.89 if oven else 4.16,0.89),(0.64,0.18,0.64),brick)
    dial(k,x,1.02,1.49,0.37,k.iron,k.clay)
    k.block((x,0.78,1.51),(1.13,0.1,0.39),k.stone)
    for i in range(5):
        k.blob((x+0.084*(i-2),0.92,1.54),(0.075,0.22-0.05*abs(i-2),0.06),k.glass,1)
    for i in range(6):
        a = i*math.pi/5
        k.rod((x+0.38*math.cos(a),0.14+0.36*math.sin(a),1.29),
              (x+0.38*math.cos(a),0.14+0.36*math.sin(a),1.55),0.105,k.timber)


def tools(k):
    wing(k,-0.68,1.22,2.23,1.08,k.timber,k.tile)
    entry(k,-1.1,k.red)
    k.window(0.04,1.23,1.17,0.53,0.74,False,False)
    hearth(k,1.36,False)
    for row in range(9):
        r = 0.39-0.013*row
        for i in (-1,1):
            k.block((1.36+i*r/2,2.43+row*0.19,0.89),(r-0.008,0.186,2*r),k.stone,0.024)
    for i in range(7):
        k.block((0.51+i*0.26,2.52-0.113*i,0.39),(0.31,0.11,2.77),k.red,roll=-0.41)
    for z in (-0.83,1.69):
        k.block((1.99,0.93,z),(0.13,1.86,0.13),k.timber)
    k.lathe((0.65,0,1.57),[(0,0.23),(0.41,0.22)],k.timber)
    k.lathe((0.65,0.41,1.57),[(0,0.23),(0.15,0.11),(0.29,0.21)],k.iron,6)
    k.block((0.65,0.73,1.57),(0.71,0.11,0.28),k.iron)
    wheel = [(-0.21+0.36*math.cos(i*math.pi/8),0.4+0.36*math.sin(i*math.pi/8),1.47) for i in range(17)]
    k.path(wheel,[0.049]*17,k.plank)
    for p in wheel[::2]:
        k.rod((-0.21,0.4,1.47),p,0.025,k.plank)


def bakery(k):
    wing(k,-0.52,1.38,2.48,1.13,k.plaster,k.red)
    stack(k,-1.43,2.84)
    entry(k,-1.1,k.red)
    k.gable_roof(-1.1,1.99,2.66,0.78,0.45,1.72,k.red,4)
    k.window(0.09,1.14,1.18,0.85,0.96,False,False)
    k.window(-0.51,2.85,1.22,0.56,0.59,False)
    awning(k,0.15,1.12,1.36,False)
    produce(k,-0.13,True)
    produce(k,0.53,True)
    hearth(k,1.49,True)
    k.swag((-0.47,2.48,1.3),(0.84,2.48,1.3),(0,0,1),bloom=3)
    k.barrel(-1.8,1.47)
    for i in range(11):
        x = -1.8+k.rng.uniform(-0.22,0.22)
        y = k.rng.uniform(0.83,1.23)
        k.rod((-1.8,0.4,1.47),(x,y,1.47),0.014,k.brass)
        k.blob((x,y,1.47),(0.038,0.14,0.038),k.brass,1)


def florist(k):
    wing(k,-0.66,1.23,2.51,1.21,material("Sage","A4AE79"),slate(k))
    stack(k,-1.49,2.87)
    entry(k,-1.1,k.red)
    k.window(-0.64,2.91,1.23,0.51,0.63)
    k.window(0.02,1.14,1.18,0.61,0.81,False)
    k.block((1.25,0.96,0.1),(1.37,1.88,2.08),k.glass)
    k.block((1.25,2.18,0.1),(1.66,0.09,2.33),k.glass,roll=-0.41)
    for i in range(6):
        z = -1+i*0.44
        k.rod((1.96,0,z),(1.96,1.88,z),0.039,k.teal)
        k.rod((0.5,2.57,z),(2.03,1.91,z),0.042,k.teal)
        x = 0.55+i*0.28
        k.rod((x,0,1.16),(x,2.49-i*0.12,1.16),0.039,k.teal)
    for y in (0.54,1.51,1.88):
        k.block((1.26,y,1.18),(1.45,0.07,0.07),k.teal)
        k.block((1.97,y,0.09),(0.07,0.07,2.22),k.teal)
    for i,x in enumerate((-1.81,-0.37,0.12,0.66,1.14,1.69)):
        k.pot(x,1.52,1.28)
        k.creeper([(x,0.42,1.55),(x,0.83,1.56)],(0,0,1),bloom=i%4,thick=165,size=0.13)
        for j in range(8):
            k.blob((x+k.rng.uniform(-0.19,0.19),k.rng.uniform(0.63,0.91),1.7),
                   (0.071,)*3,k.bloom[i%4],1)
    k.creeper([(-1.87,1,1.27),(-1.74,2.14,1.29),(-0.2,2.26,1.26),(0.43,1.4,1.26)],
              (0,0,1),bloom=2,thick=155)


def sign(k,x,y,kind):
    k.block((x,y,1.48),(0.09,0.09,0.82),k.iron)
    k.rod((x,y,1.81),(x,y-0.31,1.81),0.02,k.iron)
    y -= 0.51
    dial(k,x,y,1.84,0.34,k.timber[1],k.brass)
    if kind == "inn":
        dial(k,x,y,1.88,0.19,k.brass,k.brass)
        k.rod((x+0.08,y+0.04,1.9),(x+0.08,y+0.04,1.92),0.16,k.timber[1],16)
    elif kind == "pub":
        k.block((x,y,1.89),(0.22,0.29,0.05),k.brass)
        k.block((x,y+0.13,1.9),(0.26,0.08,0.05),k.cream)
        dial(k,x+0.14,y,1.89,0.089,k.timber[1],k.brass)
    else:
        k.block((x,y,1.89),(0.03,0.37,0.04),k.brass)
        k.block((x,y+0.1,1.89),(0.39,0.03,0.04),k.brass)
        for dx in (-0.15,0.15):
            k.rod((x+dx,y+0.11,1.89),(x+dx,y-0.08,1.89),0.014,k.brass)
            k.lathe((x+dx,y-0.12,1.89),[(0,0.03),(0.05,0.09)],k.brass)


def pub(k):
    for x,half,h,z in [(-0.9,1,3.27,1.13),(1,0.91,2.99,1.29)]:
        wing(k,x,half,h,1.34,k.plaster,slate(k),z)
        k.block((x,2.04,z),(half*2+0.16,0.19,0.27),k.timber)
        k.window(x,h-0.43,z+0.08,0.81,0.79,False)
        k.block((x,h+0.55,z+0.08),(0.1,1.12,0.1),k.timber)
        k.swag((x-0.78,2.24,z+0.18),(x+0.78,2.24,z+0.18),(0,0,1),bloom=3)
    stack(k,-0.18,3.39)
    entry(k,-1.1,k.red)
    k.window(1,1.14,1.34,1.21,0.91,False)
    k.barrel(-1.81,1.49)
    k.barrel(-0.34,1.51)
    for y in (1.11,2.49):
        k.window(1.93,y,0.04,0.7,0.76,False,True,True)
    for x in (0.33,1.69):
        k.block((x,0.19,1.65),(0.11,0.38,0.28),k.timber)
    k.block((1.01,0.41,1.65),(1.61,0.1,0.31),k.plank)
    sign(k,-1.77,2.49,"pub")


def inn(k):
    townhouse(k,True)
    for x in (-1.24,0,1.24):
        k.gable_wall(x,0.46,3.85,4.68,1.14,k.plaster)
        k.gable_roof(x,4.07,4.75,0.56,0.12,1.45,k.red,4)
        k.window(x,4.06,1.25,0.38,0.46,False)
    stack(k,-1.41,4.37)
    for x in (-1.12,1.12):
        k.swag((x-0.38,2.51,1.77),(x+0.38,2.51,1.77),(0,0,1),bloom=3)
    sign(k,1.87,2.89,"inn")


def goods(k):
    blue = material("Weathered indigo","506789")
    wing(k,0,1.87,2.67,1.36,blue,slate(k))
    for i in range(13):
        k.block((0,0.11+i*0.2,1.14),(3.64,0.19,0.05),blue)
    stack(k,1.38,3.12)
    k.window(1.89,1.28,0,0.81,0.79,False,False,True)
    entry(k,0.68,k.red)
    k.window(-0.78,1.17,1.19,1.12,0.85,False,False)
    k.window(0,3.05,1.24,0.62,0.69,True,False)
    for i in range(13):
        k.block((-1.86+i*0.31,2.23,1.4),(0.31,0.11,1.13),k.stone,pitch=0.38)
    for x in (-1.78,-0.03,1.73):
        k.block((x,1,1.71),(0.14,2,0.14),k.timber)
        for dx in (-0.31,0.31):
            k.rod((x,1.59,1.71),(x+dx,2.07,1.71),0.056,k.timber)
    k.barrel(-1.39,1.51)
    for x,y in [(-0.8,0.22),(-0.4,0.22),(-0.64,0.65)]:
        k.block((x,y,1.49),(0.43,0.43,0.42),k.plank)
        k.block((x,y,1.71),(0.53,0.065,0.04),k.timber,roll=0.78)
    sign(k,1.77,2.82,"goods")


models = {"cabin": cabin, "cottage": cottage, "townhouse": townhouse,
          "inn": inn, "bakery": bakery, "florist": florist, "boathouse": boathouse,
          "hall": hall, "fountain": fountain, "pub": pub, "general-store": store,
          "hospital": hospital, "tool-house": tools, "goods": goods, "mayor": mayor,
          "police": police, "church": church, "museum": museum}
# The shop script borrows the roofs above without rebuilding the village.
if __name__ == "__main__":
    finish = runpy.run_path(str(Path(__file__).with_name("town-finish.py")))
    selected = set(sys.argv[sys.argv.index("--") + 1:]) if "--" in sys.argv else set()
    if selected - models.keys():
        raise ValueError(f"Unknown models {selected - models.keys()}")
    (assets / "town").mkdir(exist_ok=True)
    for seed, (name, build) in enumerate(models.items(), 51):
        if selected and name not in selected:
            continue
        bpy.ops.wm.read_factory_settings(use_empty=True)
        kit = Kit(seed)
        build(kit)
        if name not in {"cabin", "cottage", "townhouse", "boathouse", "hall", "fountain"}:
            finish["garden"](kit, name)
        finish["finer"](kit)
        kit.c.build(name)
        finish["shade"](kit, name)
        bpy.ops.export_scene.gltf(filepath=str(assets / "town" / (name + ".glb")), export_format="GLB",
                                  export_vertex_color="ACTIVE")
