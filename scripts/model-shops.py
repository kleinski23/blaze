"""Dispensary storefronts and camper-van stores, built with the village kit.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-shops.py -- [id ...]

Writes each GLB, its Library render and its sign face in src/farm/signs.json.
Positions are written as the game sees them: x right, y up, z toward the front door.
"""
import json
import math
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

here = Path(__file__).resolve().parent
town = runpy.run_path(str(here / "model-town.py"))
base = town["base"]
Kit, material, glow, P, assets, root = (base[n] for n in ("Kit", "material", "glow", "P", "assets", "root"))
hip, round_roof, awning = town["hip"], town["round_roof"], town["awning"]
finish = runpy.run_path(str(here / "town-finish.py"))
texture, flowers = finish["texture"], finish["flowers"]
dial, tower_wing = town["dial"], town["wing"]
thumbnail = runpy.run_path(str(here / "thumbnail.py"))["thumbnail"]


def tones(name, *colors, rough=0.9):
    return [material(f"Shop {name} {i}", c, rough) for i, c in enumerate(colors)]


class Shop(Kit):
    def __init__(self, seed):
        super().__init__(seed)
        self.hemp_green = tones("Hemp", "5C9A34", "74B23E", "468028")
        self.bud = tones("Bud", "A8CC4E", "8AB83E", "C3D868")
        self.purple = tones("Purple bud", "9A68BC", "B084CC", "7E4EA0")
        self.pistil = material("Shop pistil", "E58B34")
        self.kraft = material("Shop kraft", "C9A46C")
        self.ink = material("Shop ink", "2B3138")
        self.milk = material("Shop milk", "F4EBD4")
        self.sage = tones("Sage", "8FA27A", "849872", "9AAC85")
        self.clayish = tones("Adobe", "C8765A", "BD6B50", "D28465")
        self.navy = tones("Navy", "2F4866", "294059", "385476")
        self.plum = tones("Plum", "6E3F5C", "613650", "7C4969")
        self.mustard = tones("Mustard", "D9A033", "CC9229", "E4AE44")
        self.copper = material("Shop copper", "C8763F", 0.35)
        self.jar = material("Shop jar glass", "D7EEE4", 0.08)
        self.jar.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.24
        self.jar.surface_render_method = "BLENDED"
        self.honey = glow("Lamplight", "FFB752", 0.9)
        self.face = None
        self.emblems = []
        self.chimneys = []
        self.windscreen = material("Shop windscreen", "33525E", 0.08)
        self.openings = ("shelf", "arch")

    # ---- Cannabis ----

    def block(self, at, size, mats, bevel=0.025, roll=0.0, yaw=0.0, pitch=0.0):
        """Thin boards and shingles stay square-edged: their chamfer is too small to see
        in game and costs nearly four times the triangles."""
        if bevel > 0.035 or min(size) > 0.2:
            return super().block(at, size, mats, bevel, roll, yaw, pitch)
        turn = (Matrix.Rotation(yaw, 3, "Z") @ Matrix.Rotation(-roll, 3, "Y") @ Matrix.Rotation(pitch, 3, "X"))
        half = [s / 2 for s in size]
        centre = P(*at)
        corner = {(x, y, z): centre + turn @ P(x * half[0], y * half[1], z * half[2])
                  for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)}
        faces = []
        for axis in range(3):
            u, w = [i for i in range(3) if i != axis]
            for side in (-1, 1):
                loop = []
                for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    signs = [0, 0, 0]
                    signs[axis], signs[u], signs[w] = side, a, b
                    loop.append(corner[tuple(signs)])
                faces.append(loop)
        self.solid(faces, self.pick(mats))

    def smoke(self, x, y, z):
        """Where the game lets smoke rise."""
        self.chimneys.append([round(x, 3), round(y, 3), round(z, 3)])

    def stack(self, x, z, base, top, mats=None):
        """A brick or stone chimney with a capped, smoking pot."""
        mats = mats or self.stone
        rows = max(2, round((top - base) / 0.2))
        high = (top - base) / rows
        for row in range(rows):
            self.block((x + 0.015 * (row % 2), base + (row + 0.5) * high, z), (0.46, high * 0.96, 0.46), mats, 0.05)
        self.block((x, top + 0.05, z), (0.6, 0.1, 0.6), self.timber[1], 0.02)
        self.lathe((x, top + 0.1, z), [(0, 0.13), (0.26, 0.11)], self.clay, 10)
        self.smoke(x, top + 0.42, z)

    def stovepipe(self, x, z, base, top):
        self.rod((x, base, z), (x, top, z), 0.09, self.iron, 9)
        self.lathe((x, top, z), [(0, 0.19), (0.12, 0.03)], self.iron, 10)
        self.smoke(x, top + 0.2, z)

    def hemp(self, at, size, mats=None, u=(1, 0, 0), v=(0, 1, 0), fingers=7):
        """A serrated fan leaf in the plane of `u` and `v`, its stalk along -v."""
        at, u, v = Vector(at), Vector(u).normalized(), Vector(v).normalized()
        n = u.cross(v)
        mat = self.pick(mats or self.hemp_green)
        spread = {7: (0, 34, 68, 108), 5: (0, 42, 92)}[fingers]
        for index, degrees in enumerate(spread):
            for side in ((1,) if index == 0 else (-1, 1)):
                a = math.radians(degrees) * side
                along = u * math.sin(a) + v * math.cos(a)
                across = u * math.cos(a) - v * math.sin(a)
                length = size * (1 - 0.19 * index - (0.08 if index == len(spread) - 1 else 0))
                lift = n * (0.006 * size * index)
                stations = [(0, 0), (.2, .1), (.3, .075), (.45, .18), (.52, .125), (.68, .14),
                            (.74, .085), (1, 0)]
                # One face spans both halves: the leaf is flat, so a midrib adds nothing.
                for (f0, w0), (f1, w1) in zip(stations, stations[1:]):
                    low, high = at + along * length * f0 + lift, at + along * length * f1 + lift
                    corners = [low - across * length * w0, low + across * length * w0,
                               high + across * length * w1, high - across * length * w1]
                    unique = [c for i, c in enumerate(corners) if all((c - d).length > 1e-5 for d in corners[:i])]
                    self.c.face([P(*c) for c in unique], mat)
        self.rod(tuple(at), tuple(at - v * size * 0.3), size * 0.022, self.hemp_green[2], 5)

    def nug(self, at, radius, mats):
        self.c.gem(P(*at), (radius, radius, radius * 1.15), self.pick(mats), self.rng, 0.3, 5)

    def cola(self, at, size, mats=None):
        x, y, z = at
        mats = mats or self.bud
        for i in range(9):
            t = i / 8
            r = size * (0.36 - 0.24 * t)
            a = i * 2.4
            self.nug((x + math.cos(a) * r * 0.45, y + t * size * 1.15, z + math.sin(a) * r * 0.45), r, mats)
            self.nug((x + math.cos(a) * r, y + t * size * 1.15 + r * 0.5, z + math.sin(a) * r), size * 0.05,
                     [self.pistil])

    def plant(self, x, z, size=1.0, y=0.0, pot=None, buds=None):
        """A potted hemp plant about 1.5 * size tall, its broad fans turned to the street."""
        pot = pot or self.clay
        self.lathe((x, y, z), [(0, 0.17 * size), (0.3 * size, 0.24 * size), (0.31 * size, 0.28 * size),
                               (0.37 * size, 0.28 * size)], pot, 12)
        top = y + 1.18 * size
        self.rod((x, y + 0.3 * size, z), (x, top, z), 0.028 * size, self.hemp_green[2], 6)
        for height, degrees, reach, depth in ((0.52, -82, 0.56, 0.06), (0.55, 84, 0.54, 0.02),
                                              (0.76, -46, 0.55, 0.13), (0.8, 50, 0.52, 0.11),
                                              (0.95, -12, 0.42, -0.06), (0.62, 8, 0.4, 0.22)):
            a = math.radians(degrees)
            v = Vector((math.sin(a), math.cos(a), 0.34)).normalized()
            u = Vector((math.cos(a), -math.sin(a), 0))
            stalk = Vector((x, y + height * size, z + depth * size))
            centre = stalk + v * 0.14 * size
            self.rod((x, stalk.y - 0.08 * size, z), tuple(centre), 0.012 * size, self.hemp_green[2], 4)
            self.hemp(tuple(centre), reach * size, u=u, v=v)
        self.cola((x, top - 0.12 * size, z + 0.04), 0.3 * size, buds)

    def jar_of_buds(self, x, y, z, size=1.0, mats=None):
        for i in range(6):
            a = i * 2.4
            self.nug((x + math.cos(a) * 0.05 * size, y + (0.065 + i * 0.03) * size,
                      z + math.sin(a) * 0.05 * size), 0.07 * size, mats or self.bud)
        self.lathe((x, y, z), [(0, 0.125 * size), (0.25 * size, 0.125 * size), (0.29 * size, 0.09 * size)],
                   self.jar, 10)
        self.lathe((x, y + 0.29 * size, z), [(0, 0.095 * size), (0.045 * size, 0.095 * size)], self.kraft, 10)

    def hanging(self, x, y, z, count=3, gap=0.24, mats=None):
        """Branches hung head-down to cure from a cord."""
        span = gap * (count - 1)
        self.rod((x - span / 2 - 0.1, y, z), (x + span / 2 + 0.1, y, z), 0.012, self.kraft, 5)
        for i in range(count):
            u = x - span / 2 + i * gap
            self.rod((u, y, z), (u, y - 0.14, z), 0.008, self.kraft, 4)
            for j in range(6):
                t = j / 5
                self.nug((u + math.sin(j * 2.2) * 0.035, y - 0.15 - t * 0.27, z + math.cos(j * 2.2) * 0.03),
                         0.065 - abs(t - 0.6) * 0.035, mats or self.bud)
            for side in (-1, 1):
                self.hemp((u + side * 0.02, y - 0.17, z + 0.02), 0.17, v=(side * 0.55, -1, 0), fingers=5)

    def badge(self, x, y, z, radius, face=None, rim=None, leaf=None):
        face, rim = face or self.teal[1], rim or self.brass
        self.roundel(x, y, z + 0.085, radius * 1.7)
        self.rod((x, y, z - 0.1), (x, y, z), radius, rim, 28)
        self.rod((x, y, z), (x, y, z + 0.025), radius * 0.85, face, 28)
        self.hemp((x, y - radius * 0.2, z + 0.05), radius * 0.92, [leaf or self.milk])

    def roundel(self, x, y, z, size):
        """Where the game letters the shop's logo over the leaf, once the player names one."""
        size = round(size, 3)
        self.emblems.append(["", round(x, 3), round(y, 3), round(z, 3), size, size, "emblem"])

    def sign(self, text, x, y, z, width, board=None, colour="cream", height=0.45):
        """A painted board; the game letters it from signs.json."""
        self.block((x, y, z - 0.04), (width + 0.3, 0.66, 0.1), self.timber[1], 0.05)
        self.block((x, y, z + 0.02), (width + 0.14, 0.52, 0.04), board or self.ink, 0.02)
        for side in (-1, 1):
            self.blob((x + side * (width / 2 + 0.11), y, z + 0.035), (0.035, 0.035, 0.03), self.brass, 1)
        self.face = [text, round(x, 3), round(y, 3), round(z + 0.06, 3), round(width, 3), height, colour]

    # ---- Shopfront parts ----

    def counter_window(self, x, y, z, width, trim=None):
        """A lit window stocked with jars over a serving sill."""
        trim = trim or self.cream
        self.window_dress(self.openings[0], x, y, z, width, trim)
        self.block((x, y, z), (width, 1.3, 0.07), self.honey, 0.01)
        for dy in (-0.66, 0.68):
            self.block((x, y + dy, z + 0.08), (width + 0.2, 0.12, 0.2), trim, 0.03)
        for side in (-1, 1):
            self.block((x + side * (width / 2 + 0.045), y, z + 0.06), (0.11, 1.32, 0.14), trim, 0.025)
        count = max(3, int(width / 0.36))
        for row, level in enumerate((-0.6, -0.14)):
            self.block((x, y + level - 0.02, z + 0.16), (width, 0.045, 0.24), self.plank, 0.012)
            for i in range(count):
                u = x - width / 2 + (i + 0.5) * width / count
                self.jar_of_buds(u, y + level, z + 0.17, 1.18, self.purple if (i + row) % 3 == 0 else self.bud)
        self.block((x, y - 0.75, z + 0.24), (width + 0.36, 0.09, 0.48), self.plank, 0.03)
        for side in (-1, 1):
            self.rod((x + side * width * 0.4, y - 1.02, z + 0.02), (x + side * width * 0.4, y - 0.8, z + 0.34),
                     0.035, self.timber, 5)

    def window_dress(self, style, x, y, z, width, trim):
        half = width / 2
        if style == "arched":
            for i in range(15):
                a = math.pi * (i + 0.5) / 15
                self.block((x + math.cos(a) * (half + 0.04), y + 0.72 + math.sin(a) * 0.4, z + 0.09),
                           (0.24, 0.17, 0.2), self.stone, 0.05, roll=math.atan2(math.sin(a) * half, math.cos(a) * 0.4))
            fan = [(x + math.cos(i * math.pi / 16) * half, y + 0.7 + math.sin(i * math.pi / 16) * 0.34, z - 0.03)
                   for i in range(17)]
            self.c.face([P(*v) for v in fan], self.honey)
            for a in (0.55, 1.2, math.pi / 2, 1.94, 2.6):
                self.rod((x, y + 0.72, z + 0.02), (x + math.cos(a) * half, y + 0.72 + math.sin(a) * 0.34, z + 0.02),
                         0.025, trim, 5)
        elif style == "hood":
            for row in range(3):
                self.block((x, y + 1.05 - row * 0.1, z + 0.16 + row * 0.22), (width + 0.5 + row * 0.08, 0.07, 0.3),
                           self.tile, 0.025, pitch=0.42)
            for side in (-1, 1):
                self.path([(x + side * (half + 0.18), y + 0.45, z + 0.04), (x + side * (half + 0.18), y + 0.9, z + 0.62)],
                          [0.045, 0.045], self.timber, 5)
        elif style == "hatch":
            self.block((x, y + 1.02, z + 0.42), (width + 0.16, 0.08, 0.76), self.plank, 0.02, pitch=-0.35)
            for side in (-1, 1):
                self.rod((x + side * half, y + 0.55, z + 0.12), (x + side * half, y + 1.12, z + 0.68), 0.022, self.iron, 5)
                self.block((x + side * (half + 0.28), y, z + 0.06), (0.36, 1.3, 0.08), self.teal[0], 0.03)
                for dy in (-0.4, 0.0, 0.4):
                    self.block((x + side * (half + 0.28), y + dy, z + 0.11), (0.3, 0.07, 0.03), self.teal[2], 0.01)
        elif style == "awning":
            stripes = int(width / 0.24) + 1
            wide = (width + 0.3) / stripes
            paint = self.pick([self.red[0], self.teal[0], self.mustard[0]])
            for i in range(stripes):
                u = x - (width + 0.3) / 2 + (i + 0.5) * wide
                cloth = paint if i % 2 else self.milk
                self.block((u, y + 0.99, z + 0.4), (wide + 0.004, 0.05, 0.8), cloth, 0.012, pitch=0.36)
                self.rod((u - wide / 2, y + 0.84, z + 0.78), (u + wide / 2, y + 0.84, z + 0.78), 0.06, cloth, 8)

    def glass_door(self, x, z, paint):
        self.block((x, 1.24, z), (1.2, 2.25, 0.1), self.timber[1], 0.05)
        for side in (-1, 1):
            self.block((x + side * 0.26, 1.2, z + 0.05), (0.48, 2.04, 0.06), paint, 0.03)
            self.block((x + side * 0.26, 1.42, z + 0.09), (0.34, 1.34, 0.03), self.honey, 0.02)
            self.block((x + side * 0.26, 1.42, z + 0.11), (0.025, 1.34, 0.02), self.brass, 0.005)
            self.rod((x + side * 0.07, 0.95, z + 0.14), (x + side * 0.07, 1.35, z + 0.14), 0.025, self.brass, 6)
        self.block((x, 2.45, z + 0.06), (1.4, 0.18, 0.22), self.stone, 0.05)
        self.badge(x, 2.78, z + 0.12, 0.2, self.ink)

    def noren_door(self, x, z, paint):
        self.block((x, 1.2, z), (1.14, 2.18, 0.1), self.timber[1], 0.04)
        self.block((x, 1.12, z + 0.05), (0.92, 1.98, 0.03), self.honey, 0.01)
        self.rod((x - 0.66, 2.18, z + 0.2), (x + 0.66, 2.18, z + 0.2), 0.035, self.timber, 7)
        for i in range(3):
            self.block((x - 0.32 + i * 0.32, 1.7, z + 0.2), (0.29, 0.92, 0.025), paint, 0.006)
        self.badge(x, 1.78, z + 0.24, 0.24, self.ink)

    def barn_door(self, x, z, paint):
        self.block((x, 1.25, z), (1.16, 2.24, 0.08), self.timber[1], 0.03)
        self.block((x, 1.22, z + 0.04), (0.98, 2.1, 0.06), paint, 0.02)
        for y in (0.34, 1.2, 2.1):
            self.block((x, y, z + 0.09), (0.98, 0.11, 0.04), self.milk, 0.01)
        for y in (0.77, 1.65):
            self.block((x, y, z + 0.085), (0.09, 1.22, 0.03), self.milk, 0.008, roll=0.83)
        self.rod((x - 0.9, 2.42, z + 0.14), (x + 0.9, 2.42, z + 0.14), 0.035, self.iron, 7)
        self.badge(x, 1.65, z + 0.13, 0.22, self.ink)

    def entrance(self, x, z, paint):
        other = {"glass": self.glass_door, "noren": self.noren_door, "barn": self.barn_door}.get(self.openings[1])
        if other:
            self.block((x, 0.07, z + 0.34), (1.3, 0.14, 0.5), self.stone, 0.05)
            other(x, z, paint)
            return
        self.door(x, z + 0.02, 0.96, 2.15, paint, 0.18)
        self.block((x, 0.07, z + 0.34), (1.3, 0.14, 0.5), self.stone, 0.05)
        self.badge(x, 1.72, z + 0.14, 0.2, self.ink)

    def body(self, width, height, depth, finish, posts=None, footing=True):
        half, back = width / 2, depth / 2
        self.block((0, height / 2, 0), (width, height, depth), finish, 0.06)
        if footing:
            self.footing(-half, half, -back, back, 0.3)
        for side in (-1, 1):
            for end in (-1, 1):
                self.block((side * half, height / 2, end * back), (0.17, height, 0.17), posts or self.timber, 0.04)
        for z in (-back, back):
            self.block((0, height - 0.04, z), (width + 0.2, 0.16, 0.17), posts or self.timber, 0.04)

    def sides(self, width, depth, y=1.45, shutters=False):
        for side in (-1, 1):
            for z in (-depth * 0.22, depth * 0.22):
                self.window(side * (width / 2 + 0.02), y, z, 0.55, 0.75, shutters, False, True)

    def front(self, z=1.6, door=-1.38, window=0.72, span=2.2, paint=None, trim=None):
        self.entrance(door, z, paint or self.teal[0])
        self.counter_window(window, 1.45, z + 0.03, span, trim)

    def gable(self, width, height, rise, depth, tiles, fill, rows=8):
        for z in (-depth / 2 + 0.06, depth / 2 - 0.06):
            self.gable_wall(0, width / 2, height, height + rise, z, fill)
        self.gable_roof(0, height - 0.06, height + rise + 0.1, width / 2 + 0.3,
                        -depth / 2 - 0.3, depth / 2 + 0.34, tiles, rows, 0.34)

    def flat(self, width, depth, y, coping, deck):
        self.block((0, y + 0.02, 0), (width - 0.1, 0.1, depth - 0.1), deck, 0.02)
        for z in (-depth / 2, depth / 2):
            self.block((0, y + 0.14, z), (width + 0.24, 0.3, 0.22), coping, 0.07)
        for x in (-width / 2, width / 2):
            self.block((x, y + 0.14, 0), (0.22, 0.3, depth), coping, 0.07)

    def porch(self, width, z, y=2.62, tiles=None):
        for x in (-width / 2, width / 2):
            self.block((x, y / 2, z + 0.75), (0.15, y, 0.15), self.timber, 0.035)
            self.block((x, 0.16, z + 0.75), (0.3, 0.32, 0.3), self.stone, 0.07)
            self.rod((x, y - 0.4, z + 0.75), (x * 0.82, y, z + 0.75), 0.04, self.timber, 5)
        self.block((0, y, z + 0.75), (width + 0.2, 0.15, 0.16), self.timber, 0.04)
        for i in range(round(width / 0.3) + 1):
            x = -width / 2 + i * width / round(width / 0.3)
            for row in range(3):
                self.block((x, y + 0.28 - row * 0.09, z + 0.18 + row * 0.3), (0.29, 0.07, 0.36),
                           tiles or self.red, 0.025, pitch=0.3)

    def chalkboard(self, x, z):
        for lean in (-1, 1):
            self.block((x, 0.42, z + lean * 0.13), (0.62, 0.86, 0.06), self.plank, 0.02, pitch=-lean * 0.3)
        self.block((x, 0.45, z + 0.165), (0.48, 0.64, 0.025), self.ink, 0.008, pitch=-0.3)
        self.hemp((x, 0.4, z + 0.215), 0.24, [self.milk], v=(0, 1, -0.31))

    def crate(self, x, z, size=0.5, y=0.0, stocked=False):
        self.block((x, y + size / 2, z), (size, size, size), self.plank, 0.03)
        for dy in (0.16, 0.84):
            self.block((x, y + size * dy, z), (size + 0.04, size * 0.13, size + 0.04), self.timber, 0.012)
        if stocked:
            for i in (-1, 0, 1):
                self.jar_of_buds(x + i * size * 0.3, y + size, z, 0.85, self.purple if i == 0 else self.bud)

    def forecourt(self, width, z):
        columns = round(width / 0.48)
        for row in range(3):
            for i in range(columns + 1 - row % 2):
                x = -width / 2 + 0.24 * (row % 2) + i * width / columns
                self.block((x, 0.035, z + 0.34 + row * 0.31), (0.4 + 0.03 * ((i + row) % 3), 0.07, 0.27),
                           self.stone, 0.03)


# ---- Storefronts. Each keeps its name; the silhouette is what tells them apart. ----

def apothecary(k):
    k.body(4.6, 2.75, 3.2, k.teal[1], posts=k.cream)
    k.front(paint=k.plank[0])
    k.sides(4.6, 3.2)
    k.gable(4.6, 2.75, 1.75, 3.2, k.red, k.plaster)
    k.sign("THYME", 0, 3.02, 2.06, 1.9, k.milk, "ink")
    k.badge(0, 3.82, 1.66, 0.34)
    k.hanging(0.72, 2.6, 1.98, 6, 0.3)
    for row in range(6):
        k.block((1.5, 3.4 + row * 0.19, -0.7), (0.46, 0.18, 0.46), k.stone, 0.05)
    k.creeper([(2.34, 0.2, 1.65), (2.42, 1.4, 1.66), (2.3, 2.6, 1.68)], (0, 0, 1), 0.11, bloom=2)
    k.plant(2.75, 1.75, 1.0)
    k.plant(-2.6, 1.8, 0.8)
    k.barrel(-2.65, 0.6, 1.4)
    k.chalkboard(2.15, 2.55)


def deco(k):
    k.body(5.1, 2.95, 3.2, k.milk, posts=k.ink)
    k.front(window=0.78, paint=k.ink, trim=k.brass)
    k.sides(5.1, 3.2)
    for i in range(3):
        w, d = 5.3 - i * 1.3, 3.42 - i * 0.65
        k.block((0, 3.14 + i * 0.4, 0), (w, 0.38, d), k.teal[1], 0.05)
        k.block((0, 3.35 + i * 0.4, 0), (w + 0.1, 0.07, d + 0.1), k.brass, 0.02)
    for side in (-1, 1):
        for i in range(3):
            k.block((side * (2.44 - i * 0.16), 1.85 - i * 0.02, 1.7), (0.075, 3.5 - i * 0.34, 0.1), k.brass, 0.012)
    for i in range(-5, 6):
        a = i * 0.27
        k.block((math.sin(a) * 0.72, 4.0 + math.cos(a) * 0.72, 0.9), (0.09, 0.8 - abs(i) % 2 * 0.3, 0.09),
                k.brass, 0.02, roll=a)
    k.badge(0, 4.12, 1.12, 0.6, k.ink, leaf=k.brass)
    k.sign("AURELIA", 0, 3.12, 1.82, 2.6, k.teal[0])
    for i in range(13):
        k.block(((i - 6) * 0.37, 2.55, 1.98), (0.34, 0.1, 0.8), k.brass if i % 2 else k.ink, 0.02)
    for side in (-1, 1):
        k.plant(side * 2.85, 2.0, 1.0, pot=k.ink)


def lantern(k):
    k.body(4.7, 2.75, 3.2, k.milk, posts=k.timber)
    k.front(paint=k.red[0], trim=k.timber[0])
    k.sides(4.7, 3.2)
    hip(k, 2.72, k.navy, 3.05, 2.15, 0.3)
    k.block((0, 3.9, 0), (2.8, 0.75, 1.7), k.timber, 0.05)
    for x in (-0.9, -0.3, 0.3, 0.9):
        k.block((x, 3.92, 0.87), (0.34, 0.42, 0.04), k.honey, 0.01)
    hip(k, 4.25, k.navy, 2.05, 1.4, 0.3)
    for side in (-1, 1):
        for y, half, deep in ((2.82, 3.0, 2.1), (4.35, 2.0, 1.35)):
            k.path([(side * (half - 0.3), y, deep - 0.1), (side * half, y + 0.08, deep),
                    (side * (half + 0.14), y + 0.34, deep + 0.05)], [0.09, 0.08, 0.035], k.red)
    k.badge(0, 3.9, 1.1, 0.38, k.red[1])
    k.sign("KIRI", 0, 3.02, 2.28, 1.5, k.red[1])
    for i in range(6):
        x = -0.28 + i * 0.4
        k.block((x, 2.3, 1.95), (0.37, 0.42, 0.04), k.navy[0], 0.012)
        k.hemp((x, 2.22, 1.99), 0.17, [k.milk])
    for x in (-2.35, 2.35):
        k.rod((x, 2.62, 2.0), (x, 2.45, 2.0), 0.012, k.iron, 5)
        k.blob((x, 2.18, 2.0), (0.22, 0.3, 0.22), k.honey, 2, 0.02)
        for dy in (-0.29, 0.27):
            k.lathe((x, 2.18 + dy, 2.0), [(0, 0.11), (0.05, 0.11)], k.ink, 12)
    for side in (-1, 1):
        k.plant(side * 2.75, 2.05, 0.95, pot=k.navy[0])


def desert(k):
    k.body(4.8, 2.95, 3.3, k.clayish[0], posts=k.clayish[1], footing=False)
    k.front(z=1.65, paint=k.teal[0])
    k.sides(4.8, 3.3)
    for i in range(15):
        x = (i - 7) * 0.34
        k.blob((x, 3.0 + 0.16 * math.cos(x * 1.1), 1.62), (0.27, 0.2, 0.17), k.clayish[0], 2, 0.05)
        k.blob((x, 3.0, -1.62), (0.27, 0.2, 0.17), k.clayish[0], 2, 0.05)
    for side in (-1, 1):
        k.block((side * 2.38, 3.05, 0), (0.28, 0.3, 3.2), k.clayish[0], 0.12)
    for i in range(8):
        k.rod(((i - 3.5) * 0.6, 2.62, 1.5), ((i - 3.5) * 0.6, 2.62, 2.05), 0.085, k.timber, 9)
    round_roof(k, -1.15, 3.0, -0.35, 1.05, 1.15, k.clayish, True)
    k.hanging(0.72, 2.5, 2.05, 6, 0.32)
    k.sign("MESA", 0.75, 3.22, 1.86, 1.7, k.teal[1])
    k.badge(-1.38, 2.86, 1.82, 0.36, k.milk, k.teal[0], k.teal[1])
    k.plant(1.35, -0.55, 0.9, 3.0)
    for x, z, s in ((2.8, 1.8, 1.2), (-2.75, 1.85, 0.85), (2.8, 0.7, 0.8)):
        k.plant(x, z, s, pot=k.teal[0])
    for x in (-2.55, -2.95):
        k.blob((x, 0.22, 2.45), (0.2, 0.24, 0.2), k.clayish, 2, 0.04)


def neon(k):
    mint, rose = glow("Mint tube", "4BFFD2", 1.6), glow("Rose tube", "FF629D", 1.6)
    k.body(4.8, 2.95, 3.2, k.ink, posts=k.plum)
    k.front(paint=k.plum[0], trim=k.plum[2])
    k.sides(4.8, 3.2)
    k.flat(4.8, 3.2, 2.98, k.plum, k.ink)
    k.block((-0.6, 3.75, -0.3), (3.0, 1.2, 2.3), k.plum[0], 0.12)
    for i in range(6):
        k.block((-1.55, 3.45 + i * 0.13, 0.88), (0.85, 0.06, 0.07), k.ink, 0.01)
    k.rod((0.1, 4.1, 0.86), (0.1, 4.1, 0.95), 0.92, k.ink, 32)
    for radius, mat in ((0.92, rose), (0.8, mint)):
        points = [(0.1 + radius * math.cos(i * math.tau / 32), 4.1 + radius * math.sin(i * math.tau / 32), 0.99)
                  for i in range(33)]
        k.path(points, [0.028] * 33, mat, 6)
    k.hemp((0.1, 3.82, 1.02), 0.72, [mint])
    k.roundel(0.1, 4.1, 1.07, 1.52)
    for y, mat in ((3.29, rose), (0.42, mint)):
        k.rod((-2.45, y, 1.75), (2.45, y, 1.75), 0.03, mat, 8)
    for side in (-1, 1):
        k.rod((side * 2.45, 0.42, 1.75), (side * 2.45, 3.29, 1.75), 0.03, rose, 8)
    k.block((0.72, 2.5, 1.98), (2.6, 0.12, 0.66), k.plum[1], 0.04)
    k.rod((-0.56, 2.45, 2.3), (2.0, 2.45, 2.3), 0.025, mint, 8)
    k.sign("AFTERGLOW", -0.15, 3.02, 1.84, 2.9)
    for x in (1.55, 1.95):
        k.rod((x, 3.0, -0.9), (x, 4.3 + x * 0.2, -0.9), 0.13, k.iron, 12)
        k.lathe((x, 4.2 + x * 0.2, -0.9), [(0, 0.15), (0.06, 0.15)], rose, 12)
    for side in (-1, 1):
        k.plant(side * 2.85, 2.0, 1.05, pot=k.plum[0], buds=k.purple)


def alpine(k):
    k.block((0, 0.13, 0), (5.2, 0.26, 3.5), k.stone[0], 0.06)
    k.footing(-2.55, 2.55, -1.75, 1.75, 0.34)
    for i in range(14):
        y = 0.4 + i * 0.31
        half = 2.45 - i * 0.165
        k.block((0, y, 0), (half * 2, 0.3, 3.1), k.timber[i % 3], 0.07)
    k.gable_roof(0, 0.32, 5.15, 2.95, -1.9, 2.05, k.tile, 13, 0.36)
    k.entrance(-0.95, 1.56, k.teal[0])
    k.counter_window(0.6, 1.45, 1.62, 1.5)
    k.sign("SUMMIT", 0, 2.66, 1.98, 1.6, k.teal[1])
    for x, w in ((-0.38, 0.5), (0.38, 0.5)):
        k.block((x, 3.45, 1.6), (w, 0.62, 0.05), k.honey, 0.01)
    k.block((0, 3.8, 1.66), (1.5, 0.09, 0.08), k.cream, 0.02)
    k.badge(0, 4.18, 1.72, 0.27)
    k.hanging(0.6, 2.24, 1.95, 4, 0.34)
    k.plant(-2.35, 2.25, 0.85)
    k.plant(2.35, 2.25, 0.95)
    for row in range(3):
        for i in range(3 - row):
            x = 1.55 + i * 0.3 + row * 0.15
            k.rod((x, 0.16 + row * 0.25, 1.9), (x, 0.16 + row * 0.25, 2.3), 0.14, k.timber, 9)
            k.rod((x, 0.16 + row * 0.25, 2.3), (x, 0.16 + row * 0.25, 2.32), 0.1, k.plank[2], 9)


def pavilion(k):
    """A round grow dome: the counter curves beneath a glasshouse full of plants."""
    k.lathe((0, 0, 0), [(0, 2.35), (0.3, 2.3)], k.stone, 24)
    k.lathe((0, 0.3, 0), [(0, 1.95), (2.35, 1.95)], k.sage[0], 24)
    for i in range(12):
        a = i * math.tau / 12 + math.pi / 12
        k.rod((2.12 * math.sin(a), 0.3, 2.12 * math.cos(a)), (2.12 * math.sin(a), 2.75, 2.12 * math.cos(a)),
              0.08, k.timber, 8)
    k.lathe((0, 2.65, 0), [(0, 2.34), (0.24, 2.34)], k.teal, 24)
    k.lathe((0, 2.89, 0), [(0, 2.05), (0.14, 2.0)], k.plank, 24)
    k.entrance(-0.98, 1.82, k.teal[0])
    k.counter_window(0.62, 1.45, 1.86, 1.45)
    for side in (-1, 1):
        for turn in (1.25, 2.0):
            x, z = side * 1.98 * math.sin(turn), 1.98 * math.cos(turn)
            k.block((x, 1.55, z), (0.62, 0.95, 0.06), k.honey, 0.01, yaw=-side * turn)
    for i in range(5):
        a = i * math.tau / 5 + 0.4
        k.plant(0.9 * math.sin(a), 0.9 * math.cos(a), 0.85, 3.02)
    k.plant(0, 0, 1.25, 3.02)
    for i in range(12):
        a = i * math.tau / 12
        rib = [(1.9 * math.cos(t) * math.sin(a), 3.0 + 1.85 * math.sin(t), 1.9 * math.cos(t) * math.cos(a))
               for t in (j * math.pi / 16 for j in range(9))]
        k.path(rib, [0.032] * 9, k.milk, 6)
    k.lathe((0, 3.0, 0), [(1.85 * math.sin(t), 1.89 * math.cos(t) + 0.01) for t in
                          (j * math.pi / 16 for j in range(9))], k.jar, 24)
    k.blob((0, 4.93, 0), (0.14, 0.18, 0.14), k.brass)
    k.sign("ORBIT", 0, 2.77, 2.36, 1.5, k.teal[1])
    for side in (-1, 1):
        k.plant(side * 2.55, 1.65, 0.9)


def millworks(k):
    brick = tones("Brick", "A8523C", "B86046", "974631", "C27055")
    k.body(5.1, 2.95, 3.2, brick[0], posts=k.iron)
    for row in range(14):
        for i in range(19):
            x = -2.42 + i * 0.27 + (row % 2) * 0.13
            if x < 2.45:
                k.block((x, 0.36 + row * 0.18, 1.61), (0.25, 0.16, 0.05), brick, 0.02)
    k.front(z=1.65, paint=k.teal[1], trim=k.iron)
    k.sides(5.1, 3.2)
    for x in (-1.7, 0.0, 1.7):
        k.block((x, 3.4, 0), (1.93, 0.14, 3.4), k.iron, 0.03, roll=0.44)
        for z in (-1.55, 1.58):
            face = [P(x - 0.85, 2.98, z), P(x + 0.85, 2.98, z), P(x + 0.85, 3.78, z)]
            k.c.face(face, k.timber[1])
        k.block((x + 0.87, 3.4, 0), (0.08, 0.68, 3.1), k.honey, 0.01)
    k.rod((1.95, 3.0, -1.0), (1.95, 5.25, -1.0), 0.33, brick[1], 14, 0.26)
    for y in (3.5, 4.4, 5.22):
        k.lathe((1.95, y, -1.0), [(0, 0.37), (0.1, 0.37)], k.iron, 14)
    k.smoke(1.95, 5.45, -1.0)
    k.sign("FOUNDRY", 0, 2.92, 1.94, 2.5)
    k.badge(-1.98, 3.5, 1.72, 0.36, k.iron, k.copper)
    k.path([(2.68, 0.2, 1.4), (2.68, 2.6, 1.4), (2.68, 2.85, -0.9), (2.3, 3.15, -1.0)], [0.09] * 4, k.copper, 9)
    k.barrel(-2.75, 1.9, 1.35)
    k.barrel(-2.8, 1.2, 1.1)
    k.plant(2.95, 1.9, 1.0, pot=k.iron)
    k.crate(2.35, 2.55, 0.46, stocked=True)


def seaside(k):
    red = tones("Lighthouse red", "B94A39", "A94032")
    k.body(4.5, 2.75, 3.2, k.milk, posts=k.navy)
    for i in range(12):
        k.block((0, 0.42 + i * 0.19, 1.6), (4.4, 0.025, 0.04), k.navy[2], 0.006)
    k.front(door=-1.33, window=0.68, span=2.1, paint=k.navy[0])
    k.sides(4.5, 3.2)
    k.gable(4.5, 2.75, 1.35, 3.2, k.navy, k.milk)
    awning(k, 0.68, 1.62, 2.55, True)
    k.sign("TIDEPOOL", 0, 3.0, 2.04, 2.4, k.navy[1])
    k.badge(0, 3.66, 1.66, 0.27, k.navy[0])
    x, z = 2.75, -0.55
    for i in range(6):
        k.lathe((x, i * 0.7, z), [(0, 0.82 - i * 0.055), (0.7, 0.765 - i * 0.055)], red if i % 2 else k.milk, 16)
    k.lathe((x, 4.2, z), [(0, 0.68), (0.14, 0.68)], k.ink, 16)
    k.lathe((x, 4.34, z), [(0, 0.4), (0.66, 0.4)], k.honey, 10)
    for i in range(10):
        a = i * math.tau / 10
        k.rod((x + 0.43 * math.cos(a), 4.34, z + 0.43 * math.sin(a)),
              (x + 0.43 * math.cos(a), 5.0, z + 0.43 * math.sin(a)), 0.028, k.ink, 5)
    k.lathe((x, 5.0, z), [(0, 0.62), (0.5, 0.05)], red, 16)
    for y in (1.5, 3.0):
        k.window(x, y, z + 0.76 - y * 0.075, 0.26, 0.4, False, False)
    for i in range(10):
        a = i * math.tau / 10
        k.blob((2.45 + 0.24 * math.cos(a), 0.9 + 0.24 * math.sin(a), 1.8), (0.085, 0.085, 0.07),
               k.red if i % 3 else k.milk, 1, 0.05)
    k.plant(-2.6, 1.9, 1.0, pot=k.navy[0])
    k.barrel(2.75, 1.7, 1.1)
    k.hanging(-0.1, 2.36, 2.5, 3, 0.3)


def ember(k):
    for i in range(9):
        y = 0.42 + i * 0.29
        for z in (-1.6, 1.45):
            k.rod((-2.55, y, z), (2.55, y, z), 0.155, k.timber[i % 3], 10)
        for x in (-2.3, 2.3):
            k.rod((x, y + 0.13, -1.85), (x, y + 0.13, 1.72), 0.15, k.timber[(i + 1) % 3], 10)
    k.block((0, 1.45, -0.05), (4.4, 2.5, 2.85), k.timber[1], 0.02)
    k.footing(-2.45, 2.45, -1.7, 1.6, 0.36)
    k.front(z=1.6, door=-1.3, window=0.75, span=2.0, paint=k.red[1], trim=k.plank[0])
    k.sides(4.6, 3.0)
    k.gable(4.7, 2.9, 1.7, 3.3, k.tile, k.timber[0])
    k.porch(4.9, 1.75, 2.72, k.tile)
    k.sign("EMBER", 0, 2.66, 2.66, 1.9, k.red[1])
    k.badge(0, 3.7, 1.78, 0.42, k.ink)
    for row in range(10):
        k.block((1.55 + 0.02 * (row % 2), 3.3 + row * 0.2, -0.8), (0.6, 0.19, 0.6), k.stone, 0.07)
    k.hanging(0.75, 2.36, 2.3, 5, 0.33, k.purple)
    for i in range(3):
        for j in range(3 - i):
            x = 1.6 + j * 0.34 + i * 0.17
            k.rod((x, 0.17 + i * 0.29, 2.2), (x, 0.17 + i * 0.29, 2.75), 0.16, k.timber, 9)
            k.rod((x, 0.17 + i * 0.29, 2.75), (x, 0.17 + i * 0.29, 2.77), 0.12, k.plank[2], 9)
    k.plant(-2.95, 2.3, 1.0)
    k.plant(2.95, 1.2, 0.85)


def bloom(k):
    k.body(3.9, 2.8, 3.2, k.sage[0], posts=k.cream)
    k.front(door=-1.12, window=0.6, span=1.75, paint=k.plum[0])
    k.window(-1.97, 1.45, 0, 0.8, 0.8, False, False, True)
    k.gable(3.9, 2.8, 1.25, 3.2, k.plum, k.milk)
    awning(k, 0.6, 1.62, 2.1, True)
    k.sign("BLOOM", 0, 3.04, 2.0, 1.9, k.plum[0])
    k.badge(0, 3.66, 1.66, 0.24, k.plum[0])
    # The grow house leaning on the right-hand wall.
    for z in (-1.3, -0.43, 0.43, 1.3):
        k.rod((3.25, 0, z), (3.25, 1.9, z), 0.045, k.milk, 6)
        k.rod((3.25, 1.9, z), (2.0, 2.6, z), 0.045, k.milk, 6)
    for y in (0.45, 1.9):
        k.rod((3.25, y, -1.3), (3.25, y, 1.3), 0.04, k.milk, 6)
        k.rod((2.0, y, 1.3), (3.25, y, 1.3), 0.04, k.milk, 6)
    k.block((3.25, 1.18, 0), (0.02, 1.42, 2.6), k.jar, 0.004)
    k.block((2.63, 2.25, 0), (1.45, 0.02, 2.6), k.jar, 0.004, roll=-0.51)
    k.block((2.63, 0.22, 0), (1.3, 0.44, 2.66), k.stone, 0.06)
    for z in (-0.8, 0.05, 0.9):
        k.plant(2.62, z, 0.95, 0.4, buds=k.purple)
    k.creeper([(-1.95, 0.2, 1.66), (-2.0, 1.6, 1.66), (-1.85, 2.75, 1.68)], (0, 0, 1), 0.13, bloom=0)
    k.swag((-1.9, 2.72, 1.9), (1.9, 2.72, 1.9), (0, 0, 1), 3, bloom=2)
    for i in range(3):
        k.pot(0.0 + i * 0.6, 2.35, 1.1)
    k.plant(-2.45, 2.0, 1.0, pot=k.plum[0], buds=k.purple)


def honeybell(k):
    straw = tones("Thatch", "C99E4E", "B5873C", "D8B265", "A67A36")
    k.body(4.5, 2.7, 3.2, k.plaster[0])
    for x in (-0.55, 2.0):
        k.block((x, 1.4, 1.62), (0.11, 2.6, 0.07), k.timber, 0.02)
    k.front(door=-1.3, window=0.72, span=2.0, paint=k.plank[0], trim=k.timber[0])
    k.sides(4.5, 3.2)
    k.gable(4.7, 2.7, 1.85, 3.2, straw, k.plaster, 11)
    for z in (-1.75, 1.8):
        for side in (-1, 1):
            for i in range(9):
                t = i / 8
                k.blob((side * 2.6 * (1 - t), 2.64 + 1.93 * t, z), (0.17, 0.14, 0.2), straw, 1, 0.14)
    k.sign("HONEYBELL", 0, 3.0, 2.2, 2.6, k.timber[0])
    k.badge(0, 3.76, 1.74, 0.33, k.mustard[0], k.timber[0], k.timber[0])
    for x, y in ((2.65, 0.0), (3.0, 0.0), (2.82, 0.42)):
        for i, r in enumerate((0.21, 0.235, 0.22, 0.17, 0.09)):
            k.lathe((x, y + i * 0.095, 0.9), [(0, r * 0.93), (0.05, r), (0.095, r * 0.9)], straw[i % 4], 14)
        k.blob((x, y + 0.13, 1.14), (0.05, 0.065, 0.03), k.ink, 1)
    for i in range(9):
        x, y, z = 2.2 + k.rng.random() * 1.1, 1.0 + k.rng.random() * 0.9, 1.0 + k.rng.random()
        k.blob((x, y, z), (0.055, 0.042, 0.042), k.mustard, 1)
        k.blob((x, y + 0.045, z), (0.04, 0.014, 0.03), k.milk, 1)
    k.hanging(0.72, 2.46, 2.05, 5, 0.34)
    k.creeper([(-2.28, 0.2, 1.65), (-2.36, 1.5, 1.66), (-2.2, 2.6, 1.68)], (0, 0, 1), 0.13, bloom=3)
    k.plant(-2.75, 1.9, 0.95)
    k.plant(2.7, 1.95, 0.85)
    k.verge((-2.35, -1.7), (2.35, -1.7), 8)


def snowdrop(k):
    snow = tones("Snow", "F4F6F4", "E6EDF0", "FBFAF4")
    k.body(4.6, 2.75, 3.2, k.teal[1], posts=k.milk)
    for i in range(12):
        k.block((0, 0.42 + i * 0.19, 1.6), (4.45, 0.025, 0.04), k.teal[2], 0.006)
    k.front(paint=k.red[1])
    k.sides(4.6, 3.2)
    k.gable(4.6, 2.75, 1.75, 3.2, k.navy, k.teal[1])
    for side in (-1, 1):
        for row in range(9):
            t = (row + 0.5) / 9
            for i in range(11):
                if row < 2 and k.rng.random() < 0.45:
                    continue
                k.blob((side * 2.6 * (1 - t), 2.74 + 1.84 * t + 0.09, -1.72 + i * 0.35),
                       (0.27, 0.11, 0.24), snow, 1, 0.14)
    for i in range(12):
        k.blob((0, 4.68, -1.78 + i * 0.33), (0.22, 0.13, 0.22), snow, 1, 0.1)
    for side in (-1, 1):
        for i in range(9):
            t = i / 9
            k.blob((side * 2.55 * (1 - t), 2.55 + 1.85 * t, 1.99), (0.055, 0.07, 0.05), k.honey, 1)
        for i in range(5):
            k.rod((side * (2.45 - i * 0.2), 2.62, 1.92), (side * (2.45 - i * 0.2), 2.35 - (i % 2) * 0.13, 1.92),
                  0.035, snow[1], 6, 0.004)
    for row in range(8):
        k.block((-1.55, 3.4 + row * 0.2, -0.7), (0.56, 0.19, 0.56), k.red, 0.05)
    k.blob((-1.55, 5.05, -0.7), (0.4, 0.17, 0.4), snow)
    k.badge(0, 3.78, 1.84, 0.4, k.red[1])
    k.sign("SNOWDROP", 0, 3.02, 2.04, 2.5, k.red[1])
    k.hanging(0.72, 2.5, 2.0, 5, 0.34)
    for side in (-1, 1):
        x = side * 2.85
        k.lathe((x, 0, 1.9), [(0, 0.2), (0.34, 0.27)], k.plank, 10)
        for i in range(3):
            k.lathe((x, 0.34 + i * 0.36, 1.9), [(0, 0.55 - i * 0.12), (0.58, 0.02)], k.tile, 10)
            k.lathe((x, 0.64 + i * 0.36, 1.9), [(0, 0.3 - i * 0.065), (0.29, 0.0)], snow[0], 10)


def wisteria(k):
    k.body(4.9, 2.8, 3.1, k.stone[3], posts=k.plum)
    k.front(z=1.55, paint=k.plum[0], trim=k.milk)
    k.sides(4.9, 3.1)
    k.flat(4.9, 3.1, 2.85, k.plum, k.plank[0])
    # A rooftop terrace with a table among the plants.
    for x in (-2.0, -1.0, 1.0, 2.0):
        k.plant(x, -0.9, 0.85, 2.92, buds=k.purple)
    k.lathe((0, 2.92, -0.1), [(0, 0.09), (0.5, 0.07), (0.52, 0.48), (0.58, 0.48)], k.timber, 14)
    k.lathe((0, 3.5, -0.1), [(0, 0.05), (0.85, 0.04)], k.iron, 8)
    k.lathe((0, 4.2, -0.1), [(0, 1.15), (0.4, 0.05)], [k.plum[0]], 10)
    for x in (-2.55, 2.55):
        k.block((x, 1.5, 2.5), (0.17, 3.0, 0.17), k.timber, 0.04)
        k.block((x, 3.02, 2.05), (0.16, 0.18, 1.2), k.timber, 0.04)
        k.creeper([(x, 0.15, 2.6), (x * 1.02, 1.6, 2.62), (x, 2.95, 2.6)], (0, 0, 1), 0.11)
    for z in (1.75, 2.1, 2.45):
        k.block((0, 3.12, z), (5.5, 0.11, 0.13), k.timber, 0.03)
    k.swag((-2.6, 3.17, 2.55), (2.6, 3.17, 2.55), (0, 0, 1), 7)
    for i in range(27):
        x = -2.55 + i * 0.196
        drop = 2 + (i * 7) % 4 if abs(x) > 1.45 else 1
        for j in range(drop):
            k.blob((x + 0.03 * math.sin(j * 2), 2.98 - j * 0.12, 2.6), (0.095 - j * 0.012, 0.09, 0.08),
                   k.purple, 1, 0.3)
    k.sign("WISTERIA", 0, 2.68, 2.68, 2.3, k.plum[0])
    k.badge(-1.38, 2.62, 1.72, 0.27, k.plum[0])
    for x in (-1.9, 2.0):
        k.lathe((x, 0, 2.95), [(0, 0.07), (0.62, 0.06), (0.64, 0.4), (0.7, 0.4)], k.iron, 12)
        k.jar_of_buds(x - 0.12, 0.7, 2.95, 1.0, k.purple)
    k.plant(-3.05, 1.6, 1.05, buds=k.purple)
    k.plant(3.05, 1.6, 1.05, buds=k.purple)


def harbor(k):
    k.body(4.7, 2.7, 3.2, k.navy[0], posts=k.milk)
    k.front(paint=k.red[0], trim=k.milk)
    k.sides(4.7, 3.2)
    for i in range(9):
        a = -1.4 + i * 0.35
        k.block((0, 2.68 + 1.55 * math.cos(a), 1.9 * math.sin(a)), (5.0, 0.13, 0.68), k.teal, 0.04, pitch=a)
    for i in range(11):
        z = -1.65 + i * 0.33
        h = 1.55 * math.sqrt(max(0.0, 1 - (z / 1.92) ** 2))
        k.block((0, 2.7 + h / 2, z), (4.7, h, 0.33), k.navy, 0.02)
    for x in (-2.55, 2.55):
        k.path([(x, 2.68 + 1.62 * math.cos(a), 1.98 * math.sin(a)) for a in (-1.55 + i * 0.31 for i in range(11))],
               [0.075] * 11, k.milk)
    k.badge(0, 3.82, 1.72, 0.38, k.navy[1])
    k.porch(5.0, 1.55, 2.6, k.teal)
    k.sign("HARBOR", 0, 2.64, 2.46, 2.0, k.navy[1])
    for side in (-1, 1):
        for i in range(12):
            a = i * math.tau / 12
            k.blob((side * 2.12 + 0.22 * math.cos(a), 1.35 + 0.22 * math.sin(a), 1.72), (0.08, 0.08, 0.065),
                   k.red if i % 3 else k.milk, 1, 0.05)
    for i in range(14):
        k.block((-2.6 + i * 0.4, 0.09, 2.15), (0.38, 0.13, 1.15), k.plank, 0.03)
    for x in (-2.75, -1.6, 2.75):
        k.rod((x, 0, 2.75), (x, 0.55, 2.75), 0.12, k.timber, 9)
        k.lathe((x, 0.4, 2.75), [(0, 0.14), (0.08, 0.14)], k.kraft, 10)
    k.path([(-2.75, 0.44, 2.75), (-2.15, 0.2, 2.76), (-1.6, 0.44, 2.75)], [0.028] * 3, k.kraft, 5)
    k.plant(-2.95, 1.7, 1.0, pot=k.navy[1])
    k.barrel(2.9, 1.8, 1.25)
    k.crate(2.2, 2.35, 0.46, 0.15, True)


def bramble(k):
    cap = tones("Cap", "B5453A", "C25244", "A73C33")
    k.lathe((0, 0, 0), [(0, 2.25), (0.4, 2.0), (2.0, 1.85), (2.9, 1.98)], k.plaster[2], 20)
    k.block((0, 1.45, 1.35), (3.9, 2.7, 0.7), k.plaster[0], 0.2)
    k.footing(-2.0, 2.0, -1.55, 1.68, 0.36)
    k.front(z=1.7, door=-1.12, window=0.6, span=1.65, paint=k.teal[1], trim=k.timber[0])
    k.lathe((0, 2.82, 0), [(0, 1.9), (0.02, 2.95), (0.2, 3.05)], k.milk, 24)
    profile = [(3.0, 3.08), (3.3, 3.0), (3.75, 2.68), (4.2, 2.15), (4.6, 1.45), (4.85, 0.7), (4.93, 0.05)]
    k.lathe((0, 0, 0), profile, cap, 24)
    for i in range(24):
        y, r = profile[1 + i % 4]
        a = i * 2.4
        k.blob(((r + 0.02) * math.cos(a), y, (r + 0.02) * math.sin(a)), (0.2 + 0.05 * (i % 3), 0.11, 0.2),
               k.milk, 2, 0.04)
    k.sign("BRAMBLE", 0, 2.78, 3.12, 2.4, k.teal[1])
    k.badge(0, 3.66, 2.86, 0.36)
    for side in (-1, 1):
        k.window(side * 1.93, 1.4, -0.3, 0.55, 0.7, False, False, True)
        x = side * 2.5
        for dx, h, s in ((0, 0.6, 1.0), (side * 0.42, 0.36, 0.66)):
            k.rod((x + dx, 0, 1.5), (x + dx, h, 1.5), 0.11 * s, k.milk, 10)
            k.lathe((x + dx, h - 0.04, 1.5), [(0, 0.36 * s), (0.1 * s, 0.34 * s), (0.3 * s, 0.03)], cap, 14)
            k.blob((x + dx, h + 0.24 * s, 1.6), (0.07 * s,) * 3, k.milk, 1)
    k.hanging(0.6, 2.5, 2.3, 4, 0.34)
    k.plant(-2.35, 2.45, 0.8)
    k.plant(2.2, 2.4, 0.95, buds=k.purple)
    k.verge((-2.3, -1.4), (-2.3, 0.8), 6)


def brassworks(k):
    k.body(4.7, 2.85, 3.2, k.teal[1], posts=k.copper)
    k.front(paint=k.timber[0], trim=k.copper)
    k.sides(4.7, 3.2)
    k.flat(4.7, 3.2, 2.9, k.timber, k.iron)
    k.block((0, 3.55, -0.3), (1.8, 0.95, 2.2), k.teal[0], 0.05)
    for i in range(4):
        k.block(((i - 1.5) * 0.4, 3.58, 0.82), (0.3, 0.5, 0.04), k.honey, 0.01)
    k.gable_roof(0, 4.0, 4.55, 1.15, -1.55, 0.95, k.tile, 4, 0.3)
    for side in (-1, 1):
        x = side * 1.68
        k.lathe((x, 3.05, -0.2), [(0, 0.34), (0.18, 0.56), (0.7, 0.62), (1.05, 0.48), (1.3, 0.18), (1.5, 0.12)],
                k.copper, 16)
        for y in (3.45, 3.92):
            k.lathe((x, y, -0.2), [(0, 0.63), (0.06, 0.63)], k.brass, 16)
        k.blob((x, 4.6, -0.2), (0.16, 0.14, 0.16), k.brass)
        k.path([(x, 4.62, -0.2), (x, 5.05, -0.2), (side * 0.7, 5.05, -0.2), (side * 0.6, 4.35, -0.2)],
               [0.07] * 4, k.copper, 9)
        for i in range(12):
            a, b = i * math.tau / 12, (i + 1) * math.tau / 12
            k.rod((side * 1.98 + 0.34 * math.cos(a), 2.72 + 0.34 * math.sin(a), 1.82),
                  (side * 1.98 + 0.34 * math.cos(b), 2.72 + 0.34 * math.sin(b), 1.82), 0.055, k.brass, 6)
            if i % 2:
                k.rod((side * 1.98, 2.72, 1.82), (side * 1.98 + 0.33 * math.cos(a), 2.72 + 0.33 * math.sin(a), 1.82),
                      0.025, k.brass, 5)
    k.sign("COPPER", 0, 2.92, 1.88, 2.1)
    k.badge(0, 3.62, 1.06, 0.42, k.ink, k.copper, k.brass)
    awning(k, 0.72, 1.66, 2.5, False)
    k.barrel(2.75, 1.7, 1.25)
    k.barrel(-2.75, 1.0, 1.25)
    k.plant(-2.75, 1.95, 0.95, pot=k.copper)
    k.crate(2.45, 2.5, 0.44, stocked=True)


def grove(k):
    turf = tones("Turf", "6F9445", "7FA250", "628639")
    k.body(4.9, 2.85, 3.2, k.plank[0])
    for i in range(20):
        k.block((-2.3 + i * 0.242, 1.45, 1.6), (0.21, 2.6, 0.05), k.plank, 0.015)
    k.front(z=1.63, paint=k.tile[0])
    k.sides(4.9, 3.2)
    k.block((0, 3.02, 0), (5.5, 0.26, 3.95), k.timber, 0.08)
    k.block((0, 3.2, 0), (5.3, 0.16, 3.75), turf, 0.08)
    for i in range(80):
        x, z = k.rng.uniform(-2.5, 2.5), k.rng.uniform(-1.7, 1.7)
        k.blob((x, 3.3, z), (0.22, 0.12, 0.2), turf, 1, 0.3)
        if i % 9 == 0:
            k.blob((x, 3.46, z), (0.05,) * 3, k.bloom, 1)
    for x, z, s in ((-1.9, -0.8, 1.15), (-0.7, -1.0, 1.45), (0.65, -0.9, 1.2), (1.85, -0.7, 1.4),
                    (-1.5, 0.45, 0.8), (1.6, 0.55, 0.85)):
        k.plant(x, z, s, 3.18, pot=turf[2], buds=k.purple if x > 1 else None)
    k.swag((-2.7, 3.02, 2.0), (2.7, 3.02, 2.0), (0, 0, 1), 8, bloom=1)
    k.sign("GROVE", 0, 2.64, 2.1, 1.7, k.tile[2])
    k.badge(0, 3.58, 1.9, 0.38, k.tile[2])
    k.hanging(0.72, 2.32, 2.3, 4, 0.34)
    k.plant(-2.85, 1.85, 1.0)
    k.plant(2.85, 1.85, 1.0)
    k.verge((-2.55, -1.65), (2.55, -1.65), 9)


# ---- Camper vans, pulled up side on with the shop set out in front. ----

def shell(k, profile, depth, mats, round_=0.2):
    """A van body: a side outline pulled through `depth`, its edges eased toward the middle."""
    cx = sum(x for x, _ in profile) / len(profile)
    cy = sum(y for _, y in profile) / len(profile)
    half = depth / 2

    def ring(z, inset):
        return [(x + (cx - x) * inset / max(abs(cx - x), 0.6), y + (cy - y) * inset / max(abs(cy - y), 0.6), z)
                for x, y in profile]

    rings = [ring(-half, round_), ring(-half + round_ * 0.4, round_ * 0.3), ring(-half + round_, 0),
             ring(half - round_, 0), ring(half - round_ * 0.4, round_ * 0.3), ring(half, round_)]
    mat = k.pick(mats)
    for low, high in zip(rings, rings[1:]):
        for i in range(len(profile)):
            j = (i + 1) % len(profile)
            k.c.face([P(*low[i]), P(*low[j]), P(*high[j]), P(*high[i])], mat)
    for end in (rings[0][::-1], rings[-1]):
        k.c.face([P(*p) for p in end], mat)


def wheel(k, x, z, radius=0.48):
    k.rod((x, radius, z - 0.3), (x, radius, z), radius, k.ink, 24)
    k.rod((x, radius, z), (x, radius, z + 0.03), radius * 0.6, k.milk, 20)
    k.rod((x, radius, z + 0.03), (x, radius, z + 0.07), radius * 0.26, k.brass, 14)
    k.path([(x + math.cos(a) * (radius + 0.1), radius + math.sin(a) * (radius + 0.1), z - 0.08)
            for a in (i * math.pi / 10 for i in range(11))], [0.085] * 11, k.timber, 7)


def pane(k, x, y, z, width, height, frame=None):
    frame = frame or k.milk
    k.block((x, y, z), (width + 0.14, height + 0.14, 0.05), frame, 0.06)
    k.block((x, y, z + 0.03), (width, height, 0.03), k.honey, 0.05)
    for side in (-1, 1):
        k.block((x + side * (width / 2 - 0.09), y + 0.02, z + 0.06), (0.17, height - 0.06, 0.02), k.sage, 0.04)


def van_door(k, x, z, paint):
    k.block((x, 1.36, z), (1.08, 2.24, 0.06), k.milk, 0.14)
    k.block((x, 1.36, z + 0.04), (0.92, 2.08, 0.05), paint, 0.12)
    k.block((x, 1.86, z + 0.08), (0.62, 0.66, 0.03), k.milk, 0.14)
    k.block((x, 1.86, z + 0.1), (0.5, 0.54, 0.02), k.honey, 0.12)
    k.block((x + 0.3, 1.24, z + 0.1), (0.14, 0.07, 0.07), k.brass, 0.02)
    k.badge(x, 0.82, z + 0.09, 0.22, k.ink)
    k.block((x, 0.14, z + 0.34), (1.1, 0.12, 0.46), k.iron, 0.03)


def chair(k, x, z, cloth):
    for side in (-1, 1):
        k.rod((x + side * 0.24, 0, z - 0.22), (x + side * 0.24, 0.52, z + 0.2), 0.028, k.timber, 5)
        k.rod((x + side * 0.24, 0, z + 0.22), (x + side * 0.24, 0.95, z - 0.3), 0.028, k.timber, 5)
    k.block((x, 0.42, z), (0.46, 0.05, 0.42), cloth, 0.015)
    k.block((x, 0.76, z - 0.23), (0.46, 0.3, 0.05), cloth, 0.015, pitch=-0.3)


def bunting(k, a, b, sag=0.2, count=11):
    points = [tuple(a[n] + (b[n] - a[n]) * i / count - (sag * math.sin(math.pi * i / count) if n == 1 else 0)
                    for n in range(3)) for i in range(count + 1)]
    k.path(points, [0.009] * len(points), k.kraft, 4)
    for i, (x, y, z) in enumerate(points[1:-1]):
        paint = (k.red[0], k.mustard[0], k.teal[0], k.milk)[i % 4]
        k.c.face([P(x - 0.09, y, z), P(x + 0.09, y, z), P(x, y - 0.2, z)], paint)


def diner(k):
    """Rolling Leaf: a camper van, cab and windscreen to the left, serving from the side."""
    cream, teal = k.milk, k.teal
    shell(k, [(-2.9, 0.62), (2.75, 0.62), (2.95, 1.0), (2.92, 2.85), (2.55, 3.25), (-1.75, 3.25), (-2.15, 3.0),
              (-2.75, 1.95), (-3.3, 1.75), (-3.35, 1.0)], 2.2, cream, 0.22)
    shell(k, [(-2.93, 0.6), (2.78, 0.6), (2.99, 1.0), (2.99, 1.55), (-3.39, 1.55), (-3.39, 1.0)],
          2.24, teal[0], 0.22)
    k.block((-0.2, 1.58, 1.13), (6.2, 0.09, 0.05), k.brass, 0.02)
    k.block((-0.2, 0.6, 0), (5.6, 0.2, 1.7), k.ink, 0.04)
    # Windscreen on the slope of the cab, with its frame and wipers.
    low, high = (-2.77, 1.99), (-2.19, 2.99)
    for z0, z1 in ((-0.9, -0.04), (0.04, 0.9)):
        k.c.face([P(low[0] - 0.05, low[1], z1), P(low[0] - 0.05, low[1], z0), P(high[0] - 0.05, high[1], z0),
                  P(high[0] - 0.05, high[1], z1)], k.windscreen)
    for z in (-0.95, 0.0, 0.95):
        k.rod((low[0] - 0.07, low[1] - 0.04, z), (high[0] - 0.07, high[1] + 0.04, z), 0.045, k.iron, 6)
    for x, y in (low, high):
        k.rod((x - 0.07, y, -0.97), (x - 0.07, y, 0.97), 0.045, k.iron, 6)
    for x in (-2.3, 2.15):
        wheel(k, x, 1.22, 0.56)
    # Cab door and side glass.
    k.block((-1.95, 1.9, 1.11), (1.05, 1.55, 0.04), cream, 0.1)
    k.c.face([P(*v) for v in ((-2.38, 1.9, 1.15), (-1.55, 1.9, 1.15), (-1.55, 2.62, 1.15), (-2.02, 2.62, 1.15))],
             k.windscreen)
    k.block((-1.62, 1.72, 1.15), (0.18, 0.06, 0.05), k.brass, 0.015)
    k.badge(-1.95, 1.33, 1.16, 0.22, k.ink)
    k.counter_window(0.15, 1.95, 1.12, 2.1, k.brass)
    pane(k, 2.1, 2.25, 1.11, 0.78, 0.72)
    for i in range(11):
        x = -1.05 + i * 0.24
        stripe = k.red[0] if i % 2 else cream
        k.block((x, 2.82, 1.55), (0.237, 0.06, 0.9), stripe, 0.012, pitch=0.3)
        k.rod((x - 0.11, 2.66, 1.98), (x + 0.11, 2.66, 1.98), 0.06, stripe, 8)
    for x in (-1.02, 1.32):
        k.rod((x, 1.2, 1.15), (x, 2.66, 1.97), 0.022, k.iron, 6)
    # Lamps, bumpers, mirror and the spare on the back.
    for z in (-0.65, 0.65):
        k.blob((-3.37, 1.32, z), (0.07, 0.14, 0.14), k.honey, 2, 0.02)
    k.block((-3.42, 0.72, 0), (0.2, 0.17, 2.2), cream, 0.06)
    k.block((2.98, 0.72, 0), (0.2, 0.17, 2.2), cream, 0.06)
    k.rod((-2.62, 1.9, 1.1), (-2.85, 2.1, 1.42), 0.025, k.iron, 6)
    k.blob((-2.86, 2.16, 1.45), (0.06, 0.13, 0.09), k.iron, 1)
    k.rod((2.98, 1.85, 0.3), (3.2, 1.85, 0.3), 0.5, k.ink, 22)
    k.rod((3.2, 1.85, 0.3), (3.24, 1.85, 0.3), 0.24, k.milk, 16)
    # Roof: the sign, a pop-top tent, a rack and the stove pipe.
    for x in (-1.1, 1.1):
        k.rod((x, 3.2, 0.55), (x, 3.55, 0.55), 0.045, k.iron, 8)
    k.sign("ROLLING LEAF", 0, 3.72, 0.55, 3.2, k.red[1])
    k.badge(-2.05, 3.62, 0.6, 0.3, teal[1])
    k.block((0.45, 3.45, -0.45), (2.4, 0.42, 1.2), k.sage[0], 0.14, roll=0.06)
    for x in (-0.3, 0.45, 1.2):
        k.window(x, 3.46, 0.18, 0.34, 0.18, False, False)
    k.stovepipe(2.3, -0.5, 3.2, 4.1)
    for y in (1.6, 2.0, 2.4, 2.8, 3.2):
        k.rod((2.99, y, -0.75), (2.99, y, -0.35), 0.022, k.iron, 5)
    for z in (-0.75, -0.35):
        k.rod((2.99, 1.3, z), (2.99, 3.35, z), 0.025, k.iron, 6)
    k.chalkboard(1.5, 2.75)
    k.plant(3.55, 1.3, 0.95)
    k.plant(-3.55, 1.6, 0.85)
    k.crate(2.55, 2.45, 0.5, stocked=True)
    bunting(k, (-2.2, 3.05, 1.2), (2.7, 3.0, 1.2))


def bus(k):
    """Sunny Side: a split-window bus with the hatch up."""
    cream, sun = k.milk, k.mustard
    shell(k, [(-2.45, 0.55), (2.45, 0.55), (2.7, 1.0), (2.66, 2.3), (2.35, 3.02), (-2.2, 3.05), (-2.55, 2.6),
              (-2.62, 1.0)], 2.2, cream, 0.3)
    shell(k, [(-2.47, 0.53), (2.47, 0.53), (2.73, 1.0), (2.72, 1.55), (-2.66, 1.55), (-2.65, 1.0)],
          2.24, sun[0], 0.3)
    for side in (-1, 1):
        k.path([(2.72, 1.55, side * 0.85), (2.74, 1.05, side * 0.02)], [0.05, 0.05], cream, 6)
        k.blob((2.72, 0.98, side * 0.66), (0.09, 0.14, 0.14), k.honey, 2, 0.02)
        k.window(2.68, 2.15, side * 0.44, 0.62, 0.55, False, False, True)
    for x in (-1.98, 1.98):
        wheel(k, x, 1.2, 0.54)
    k.block((2.66, 0.62, 0), (0.22, 0.17, 2.1), k.milk, 0.06)
    pane(k, 1.93, 2.1, 1.12, 0.82, 0.72)
    k.block((1.93, 1.0, 1.14), (0.03, 0.95, 0.03), k.timber[1], 0.006)
    k.badge(1.93, 1.12, 1.19, 0.3, k.teal[1])
    k.counter_window(-0.4, 1.92, 1.13, 2.5, k.brass)
    k.block((-0.4, 2.9, 1.62), (2.8, 0.09, 1.05), sun[0], 0.04, pitch=-0.3)
    for i in range(10):
        k.rod((-1.77 + i * 0.3, 3.02, 2.12), (-1.53 + i * 0.3, 3.02, 2.12), 0.07, cream if i % 2 else k.teal[0], 8)
    for x in (-1.65, 0.85):
        k.rod((x, 2.62, 1.2), (x, 2.96, 1.9), 0.022, k.iron, 6)
    pane(k, -2.15, 2.1, 1.12, 0.36, 0.72)
    k.sign("SUNNY SIDE", -0.4, 3.52, 0.95, 2.6, k.teal[1])
    for x in (-1.55, 0.75):
        k.rod((x, 3.0, 0.93), (x, 3.25, 0.93), 0.035, k.iron, 6)
    k.block((-0.2, 3.1, -0.35), (3.3, 0.06, 1.2), k.iron, 0.02)
    for x, s, mats in ((-1.4, 0.8, k.clay), (1.3, 0.75, k.teal[0])):
        k.plant(x, -0.35, s, 3.12, pot=mats)
    k.block((0.0, 3.34, -0.4), (1.15, 0.42, 0.75), k.clayish, 0.1)
    for x in (-0.35, 0.35):
        k.block((x, 3.34, -0.4), (0.09, 0.45, 0.79), k.timber, 0.02)
    k.stovepipe(-2.0, -0.45, 3.0, 3.9)
    chair(k, 2.3, 2.3, k.red[0])
    k.chalkboard(1.05, 2.75)
    k.plant(-2.95, 1.6, 1.15)
    k.plant(3.1, 1.2, 0.85, buds=k.purple)
    k.crate(-2.45, 2.5, 0.48, stocked=True)
    bunting(k, (-2.45, 2.9, 1.3), (2.5, 2.85, 1.3), 0.14)


def camper(k):
    """Nomad: a sage camper truck with a sleeper over the cab."""
    shell(k, [(-2.7, 0.62), (1.15, 0.62), (1.15, 2.4), (2.55, 2.4), (2.7, 3.05), (2.4, 3.42), (-2.6, 3.42),
              (-2.75, 3.1)], 2.3, k.sage[0], 0.18)
    shell(k, [(1.15, 0.55), (2.95, 0.55), (3.05, 1.45), (2.55, 1.6), (2.15, 2.38), (1.15, 2.38)],
          2.1, k.navy[0], 0.22)
    k.block((-0.2, 0.55, 0), (5.4, 0.22, 1.7), k.ink, 0.04)
    for x in (-2.05, 2.15):
        wheel(k, x, 1.22, 0.57)
    pane(k, 1.62, 1.92, 1.06, 0.6, 0.55, k.navy[2])
    k.blob((3.0, 1.0, 0.7), (0.1, 0.14, 0.14), k.honey, 2, 0.02)
    k.block((3.02, 0.66, 0), (0.24, 0.2, 2.1), k.timber, 0.05)
    pane(k, 1.85, 2.92, 1.17, 0.7, 0.34)
    pane(k, -2.05, 2.15, 1.17, 0.78, 0.78, k.clayish[0])
    k.counter_window(-0.12, 1.9, 1.17, 1.95, k.timber[0])
    for row in range(3):
        k.block((-0.12, 2.9 - row * 0.09, 1.4 + row * 0.33), (2.3, 0.07, 0.38),
                k.clayish[0] if row % 2 else k.milk, 0.02, pitch=0.27)
    for x in (-1.2, 0.96):
        k.rod((x, 0, 2.2), (x, 2.7, 2.12), 0.035, k.timber, 7)
    for i in range(8):
        stripe = k.clayish[0] if i % 2 else k.milk
        k.rod((-1.27 + i * 0.29, 2.64, 2.2), (-1.03 + i * 0.29, 2.64, 2.2), 0.075, stripe, 8)
    k.sign("NOMAD", -0.3, 3.85, 0.75, 1.9, k.navy[1])
    for x in (-1.1, 0.5):
        k.rod((x, 3.4, 0.73), (x, 3.55, 0.73), 0.035, k.iron, 6)
    k.badge(1.95, 3.82, 0.75, 0.36, k.clayish[1])
    k.block((-1.3, 3.5, -0.35), (1.7, 0.07, 1.05), k.ink, 0.02, pitch=0.22)
    for i in range(5):
        k.block((-2.05 + i * 0.37, 3.545, -0.34), (0.3, 0.025, 0.9), k.navy[2], 0.008, pitch=0.22)
    for x, s in ((0.3, 0.75), (1.1, 0.65)):
        k.plant(x, -0.35, s, 3.42, pot=k.timber[0])
    for z in (-0.25, 0.25):
        k.rod((-2.82, 0.6, z), (-2.82, 3.6, z), 0.028, k.iron, 6)
    for i in range(10):
        k.rod((-2.82, 0.8 + i * 0.28, -0.25), (-2.82, 0.8 + i * 0.28, 0.25), 0.022, k.iron, 5)
    k.stovepipe(-2.3, -0.5, 3.4, 4.2)
    k.hanging(-0.1, 2.56, 2.14, 5, 0.3)
    chair(k, 2.45, 2.25, k.mustard[0])
    k.chalkboard(1.45, 2.8)
    k.barrel(-2.85, 1.85, 1.15)
    k.plant(3.3, 1.45, 0.95)
    k.plant(-3.2, 1.0, 1.0, buds=k.purple)
    k.crate(-2.1, 2.55, 0.48, stocked=True)


# ---- Two storeys, weave and shore. ----

def rail(k, x0, x1, y, z, mats, gap=0.22):
    count = round((x1 - x0) / gap)
    for i in range(count + 1):
        k.block((x0 + (x1 - x0) * i / count, y + 0.26, z), (0.05, 0.52, 0.05), mats, 0.01)
    k.block(((x0 + x1) / 2, y + 0.54, z), (x1 - x0 + 0.1, 0.08, 0.1), k.timber, 0.02)


def lights(k, a, b, sag=0.18, count=12):
    points = [tuple(a[n] + (b[n] - a[n]) * i / count - (sag * math.sin(math.pi * i / count) if n == 1 else 0)
                    for n in range(3)) for i in range(count + 1)]
    k.path(points, [0.008] * len(points), k.iron, 4)
    for x, y, z in points[1:-1]:
        k.blob((x, y - 0.06, z), (0.05, 0.065, 0.05), k.honey, 1)


def palm(k, x, z, height=3.4, lean=0.35):
    trunk = [(x + lean * (i / 7) ** 2, height * i / 7, z) for i in range(8)]
    k.path(trunk, [0.19 - i * 0.012 for i in range(8)], k.plank, 9)
    for i in range(1, 7):
        px, py, pz = trunk[i]
        k.lathe((px, py - 0.03, pz), [(0, 0.2 - i * 0.012), (0.06, 0.2 - i * 0.012)], k.timber, 9)
    top = Vector(trunk[-1])
    for i in range(7):
        a = i * math.tau / 7 + 0.3
        out = Vector((math.cos(a), 0, math.sin(a)))
        side = Vector((-out.z, 0, out.x))
        spine = [top + out * (1.25 * t) + Vector((0, 0.55 * math.sin(t * math.pi * 0.8) - 0.45 * t * t, 0))
                 for t in (j / 6 for j in range(7))]
        k.path([tuple(v) for v in spine], [0.025] * 7, k.hemp_green[2], 4)
        mat = k.pick(k.hemp_green)
        for j in range(1, 6):
            wide = 0.3 * (1 - j / 7)
            for edge in (-1, 1):
                face = [spine[j - 1], spine[j] + side * wide * edge - Vector((0, 0.12, 0)), spine[j]]
                k.c.face([P(*v) for v in face], mat)
    for i in range(3):
        a = i * 2.1
        k.blob((top.x + 0.13 * math.cos(a), top.y - 0.13, top.z + 0.13 * math.sin(a)), (0.13,) * 3, k.timber, 2, 0.05)


def doorway(k, x, z, y, paint, frame):
    """A plain timber doorway, for houses that have no business with a stone arch."""
    k.block((x, y + 1.06, z), (1.14, 2.12, 0.1), frame, 0.04)
    k.block((x, y + 1.02, z + 0.04), (0.9, 1.96, 0.06), paint, 0.03)
    for i in range(1, 4):
        k.block((x - 0.45 + i * 0.225, y + 1.02, z + 0.075), (0.02, 1.9, 0.015), frame, 0.004)
    k.block((x, y + 2.18, z + 0.04), (1.36, 0.17, 0.18), frame, 0.04)
    k.badge(x, y + 1.45, z + 0.14, 0.22, k.ink)


def maison(k):
    """Maison Verde: a limestone boutique with a balcony floor under a mansard."""
    stone = tones("Limestone", "E9DFC8", "DFD3B8", "F0E7D3")
    green = tones("Deep green", "2E4A3F", "27423A", "355447")
    k.body(4.8, 2.9, 3.1, stone[0], posts=stone[1])
    for y in (0.62, 1.2, 1.78, 2.36):
        k.block((0, y, 1.56), (4.7, 0.025, 0.03), stone[1], 0.006)
    k.front(z=1.56, paint=k.ink, trim=k.brass)
    k.sides(4.8, 3.1)
    k.block((0, 2.98, 0.2), (5.3, 0.2, 3.8), stone[2], 0.05)
    k.block((0, 4.15, -0.25), (4.3, 2.2, 2.5), green[0], 0.06)
    for x in (-1.45, 0.0, 1.45):
        k.block((x, 4.02, 1.02), (0.72, 1.45, 0.05), k.honey, 0.01)
        k.blob((x, 4.72, 1.0), (0.38, 0.3, 0.06), k.honey, 2, 0.0)
        for dx in (-0.4, 0.0, 0.4):
            k.block((x + dx, 4.02, 1.07), (0.06, 1.5, 0.05), k.brass, 0.012)
        k.block((x, 4.55, 1.07), (0.82, 0.05, 0.05), k.brass, 0.012)
    for x in (-2.17, 2.17):
        for z in (-1.5, 1.0):
            k.block((x, 4.15, z), (0.2, 2.25, 0.2), stone[2], 0.04)
    rail(k, -2.55, 2.55, 3.06, 1.98, k.brass, 0.2)
    k.sign("MAISON VERDE", 0, 3.04, 2.16, 2.9, green[1])
    k.block((0, 5.33, -0.25), (4.7, 0.18, 2.9), stone[2], 0.05)
    hip(k, 5.4, k.navy, 2.45, 1.6, 0.25)
    k.gable_wall(0, 0.85, 5.42, 6.5, 1.3, stone[0], 0.2)
    for side in (-1, 1):
        k.rod((side * 0.98, 5.42, 1.42), (0, 6.66, 1.42), 0.05, k.brass, 6)
    k.badge(0, 5.83, 1.45, 0.34, green[0], k.brass, k.brass)
    for side in (-1, 1):
        k.plant(side * 2.05, 1.45, 0.62, 3.08, pot=k.ink)
        k.plant(side * 2.85, 2.0, 1.1, pot=green[1])
        k.lantern(side * 2.3, 2.35, 1.78)


def loft(k):
    """Skyline: charred timber below, a glass lounge cantilevered above."""
    char = tones("Charred", "34302E", "2C2927", "3D3835")
    cedar = tones("Cedar", "B9783F", "A96C38", "C68549")
    k.body(4.9, 2.85, 3.1, char[0], posts=char[1])
    for i in range(20):
        k.block((-2.33 + i * 0.245, 1.45, 1.55), (0.07, 2.6, 0.06), char, 0.012)
    k.front(z=1.6, paint=cedar[0], trim=cedar[1])
    k.sides(4.9, 3.1)
    k.block((-0.35, 3.02, 0.15), (5.4, 0.22, 3.7), cedar, 0.04)
    k.block((-0.6, 4.05, 0.0), (4.0, 1.85, 2.9), char[2], 0.05)
    k.block((-0.6, 4.02, 1.46), (3.6, 1.35, 0.05), k.honey, 0.01)
    for i in range(7):
        k.block((-2.4 + i * 0.6, 4.02, 1.52), (0.06, 1.45, 0.07), k.ink, 0.012)
    for i in range(6):
        k.block((1.55 + i * 0.13, 4.05, 1.48), (0.07, 1.85, 0.09), cedar, 0.015)
    for x in (-1.7, 0.5):
        k.plant(x, 0.9, 0.55, 3.45, pot=k.ink)
    k.block((-0.45, 5.08, 0.05), (4.7, 0.2, 3.4), cedar, 0.04)
    rail(k, -2.75, 1.85, 5.18, 1.65, k.iron, 0.46)
    for x in (-2.7, 1.8):
        k.rod((x, 5.18, 1.55), (x, 6.35, 1.55), 0.04, k.iron, 6)
    lights(k, (-2.7, 6.33, 1.55), (1.8, 6.33, 1.55))
    for x, s in ((-2.1, 0.9), (-1.1, 0.7), (1.25, 0.95)):
        k.plant(x, -0.6, s, 5.18, pot=cedar[0], buds=k.purple if x < 0 else None)
    k.block((0.1, 5.42, -0.3), (1.2, 0.42, 0.55), k.clayish, 0.12)
    k.block((0.1, 5.68, -0.56), (1.2, 0.4, 0.18), k.clayish, 0.08)
    k.sign("SKYLINE", -0.35, 3.12, 2.08, 2.4)
    k.badge(1.95, 4.3, 1.62, 0.38, k.ink, k.copper, k.copper)
    for side in (-1, 1):
        k.plant(side * 2.85, 1.9, 1.05, pot=char[1])


def lodge(k):
    """Big Pine: a two-storey log house with a balcony under one deep roof."""
    for i in range(17):
        y = 0.42 + i * 0.29
        for z in (-1.55, 1.4):
            k.rod((-2.5, y, z), (2.5, y, z), 0.155, k.timber[i % 3], 10)
        for x in (-2.25, 2.25):
            k.rod((x, y + 0.13, -1.8), (x, y + 0.13, 1.66), 0.15, k.timber[(i + 1) % 3], 10)
    k.block((0, 2.7, -0.08), (4.3, 5.0, 2.8), k.timber[1], 0.02)
    k.footing(-2.45, 2.45, -1.65, 1.55, 0.4)
    k.front(z=1.55, door=-1.3, window=0.72, span=2.0, paint=k.red[1], trim=k.plank[0])
    k.sides(4.5, 2.9)
    k.sides(4.5, 2.9, 4.1)
    k.block((0, 2.95, 1.95), (5.2, 0.16, 1.05), k.plank, 0.04)
    for x in (-2.5, -0.62, 2.5):
        k.rod((x, 0, 2.35), (x, 2.95, 2.35), 0.11, k.timber, 9)
    for i in range(15):
        k.rod((-2.45 + i * 0.35, 3.0, 2.38), (-2.45 + i * 0.35, 3.55, 2.38), 0.05, k.plank, 7)
    k.rod((-2.6, 3.57, 2.38), (2.6, 3.57, 2.38), 0.085, k.timber, 9)
    k.door(-1.05, 1.57, 0.8, 1.6, k.plank[0], 3.04)
    for x in (0.35, 1.45):
        k.window(x, 4.05, 1.58, 0.65, 0.85)
    k.gable(4.7, 5.35, 1.8, 3.2, k.tile, k.timber[0])
    k.badge(0, 6.05, 1.78, 0.42, k.ink)
    for row in range(31):
        k.block((2.75 + 0.02 * (row % 2), 0.12 + row * 0.22, -0.55), (0.66, 0.21, 0.72), k.stone, 0.07)
    k.sign("BIG PINE", 0.0, 2.9, 2.55, 2.1, k.tile[2])
    k.hanging(0.72, 2.55, 2.1, 5, 0.34)
    for x, s in ((-2.95, 1.0), (3.05, 0.8)):
        k.lathe((x, 0, 1.6), [(0, 0.22), (0.3, 0.2)], k.timber, 9)
        for i in range(4):
            k.lathe((x, 0.3 + i * 0.42 * s, 1.6), [(0, (0.62 - i * 0.12) * s), (0.62 * s, 0.02)], k.tile, 10)
    k.plant(-2.0, 2.65, 0.8)
    k.plant(2.2, 2.6, 0.9, buds=k.purple)


def pyramid(k, y, half_w, half_d, rise, mats, rows=15, x=0.0, z=0.0):
    """Thatch laid in overlapping courses on all four faces, so no side ever goes missing."""
    for row in range(rows):
        lo, hi = row / rows, (row + 1) / rows
        w0, d0 = half_w * (1 - lo) + 0.12, half_d * (1 - lo) + 0.12
        w1, d1 = half_w * (1 - hi) + 0.05, half_d * (1 - hi) + 0.05
        low = [(-w0, d0), (w0, d0), (w0, -d0), (-w0, -d0)]
        high = [(-w1, d1), (w1, d1), (w1, -d1), (-w1, -d1)]
        for j in range(4):
            (ax, az), (bx, bz) = low[j], low[(j + 1) % 4]
            (cx, cz), (dx, dz) = high[j], high[(j + 1) % 4]
            count = max(1, round(math.hypot(bx - ax, bz - az) / 0.2))
            for i in range(count):
                u, v = i / count, (i + 1) / count
                drop = k.rng.uniform(0.02, 0.13)
                face = [(ax + (bx - ax) * u, y + rise * lo - drop, az + (bz - az) * u),
                        (ax + (bx - ax) * v, y + rise * lo - drop * 0.4, az + (bz - az) * v),
                        (cx + (dx - cx) * v, y + rise * hi + 0.06, cz + (dz - cz) * v),
                        (cx + (dx - cx) * u, y + rise * hi + 0.06, cz + (dz - cz) * u)]
                k.c.face([P(px + x, py, pz + z) for px, py, pz in face], k.pick(mats))


def weave(k):
    """Habi: stilts, woven walls, a dyed cloth band and a tall pyramid of cogon grass."""
    straw = tones("Cogon", "C29A4E", "AD8642", "D1AA60", "9C7A38")
    mats = tones("Woven", "CBA76C", "A57F46")
    red, ink, white = (tones("Dye " + n, c)[0] for n, c in (("red", "A63A2E"), ("ink", "26303A"), ("white", "EFE3C4")))
    for x in (-2.2, 0.0, 2.2):
        for z in (-1.3, 1.3):
            k.rod((x, 0, z), (x, 1.0, z), 0.19, k.timber, 9)
            k.lathe((x, 0.76, z), [(0, 0.38), (0.09, 0.38), (0.15, 0.2)], k.plank, 14)
    k.block((0, 1.05, 0.2), (5.6, 0.18, 3.9), k.plank, 0.04)
    for i in range(23):
        k.block((-2.64 + i * 0.24, 1.15, 0.2), (0.22, 0.05, 3.86), k.plank, 0.01)
    k.block((0, 2.35, -0.1), (4.3, 2.4, 2.6), mats[1], 0.03)
    for row in range(12):
        for i in range(22):
            over = (row // 2 + i // 2) % 2
            k.block((-2.0 + i * 0.19, 1.3 + row * 0.19, 1.22), (0.18, 0.18, 0.04 if over else 0.015), mats[over], 0.008)
    for x in (-2.18, -0.62, 2.18):
        k.rod((x, 1.1, 1.3), (x, 3.55, 1.3), 0.13, k.timber, 10)
        for i, paint in enumerate((red, white, ink, white, red)):
            k.lathe((x, 2.95 + i * 0.09, 1.3), [(0, 0.15), (0.075, 0.15)], paint, 12)
    doorway(k, -1.4, 1.26, 1.16, red, k.timber[1])
    k.counter_window(0.78, 2.45, 1.28, 1.95, k.timber[0])
    k.window(2.17, 2.4, -0.1, 0.8, 0.7, False, False, True)
    k.block((0, 3.62, 0), (4.9, 0.28, 3.2), k.timber[1], 0.05)
    k.block((0, 3.62, 1.62), (4.9, 0.3, 0.06), ink, 0.01)
    for i in range(14):
        k.block((-2.27 + i * 0.35, 3.62, 1.66), (0.17, 0.17, 0.03), red if i % 2 else white, 0.006, roll=math.pi / 4)
    pyramid(k, 3.7, 3.05, 2.25, 3.0, straw, 17)
    for y, size in ((6.66, 0.36), (6.86, 0.2)):
        k.lathe((0, y, 0), [(0, size), (0.2, size * 0.4)], k.timber, 8)
    for side in (-1, 1):
        k.path([(0, 6.9, 0), (side * 0.3, 7.25, 0), (side * 0.55, 7.3, 0), (side * 0.56, 7.12, 0)],
               [0.08, 0.07, 0.055, 0.03], k.timber, 7)
    # A front gablet for the sign and logo.
    k.gable_wall(0, 1.05, 3.8, 4.9, 2.0, k.timber[1], 0.5)
    k.gable_roof(0, 3.76, 5.02, 1.3, 1.3, 2.38, straw, 8, 0.16)
    k.badge(0, 4.28, 2.31, 0.3, ink, white, white)
    k.sign("HABI", 0, 3.5, 1.9, 1.5, red)
    rail(k, -2.7, -2.1, 1.14, 2.05, k.timber, 0.2)
    rail(k, -0.6, 2.7, 1.14, 2.05, k.timber, 0.2)
    for i in range(5):
        k.block((-1.4, 0.11 + i * 0.22, 3.05 - i * 0.23), (1.2, 0.1, 0.28), k.plank, 0.03)
    for side in (-1, 1):
        k.rod((-1.4 + side * 0.66, 0.0, 3.2), (-1.4 + side * 0.66, 1.15, 2.1), 0.07, k.timber, 7)
        x = -1.4 + side * 0.95
        k.rod((x, 0, 3.0), (x, 1.7, 3.0), 0.12, k.timber, 9)
        for i, paint in enumerate((red, white, ink)):
            k.lathe((x, 1.15 + i * 0.14, 3.0), [(0, 0.15), (0.1, 0.15)], paint, 10)
        k.blob((x, 1.88, 3.0), (0.15, 0.2, 0.15), k.honey, 2, 0.15)
    for x, s in ((0.55, 1.0), (1.05, 0.72), (1.5, 0.86)):
        k.lathe((x, 0, 2.6), [(0, 0.15 * s), (0.45 * s, 0.27 * s), (0.85 * s, 0.31 * s)], k.timber, 14)
        k.lathe((x, 0.85 * s, 2.6), [(0, 0.33 * s), (0.06, 0.33 * s)], white, 14)
        k.lathe((x, 0.42 * s, 2.6), [(0, 0.28 * s), (0.09, 0.29 * s)], red, 14)
    k.hanging(0.78, 3.42, 1.55, 6, 0.3)
    k.plant(3.05, 1.7, 1.2)
    k.plant(-3.05, 1.7, 1.05, buds=k.purple)
    k.plant(2.45, -0.4, 0.8, 1.16)


def tiki(k):
    """Tiki Cove: a bamboo hut on the sand with boards, torches and a leaning palm."""
    sand = tones("Sand", "E4CB93", "D9BD82", "EBD5A2")
    bamboo = tones("Bamboo", "C99A4B", "B78839", "D8AD5E")
    frond = tones("Palm thatch", "A68B3E", "8E7933", "BBA04C", "77702F")
    k.lathe((0, 0, 0.3), [(0, 3.3), (0.07, 3.05)], sand[0], 28)
    k.block((0, 1.55, -0.1), (4.3, 2.9, 2.7), bamboo[1], 0.03)
    for i in range(27):
        x = -2.12 + i * 0.163
        k.rod((x, 0.1, 1.3), (x, 3.0, 1.3), 0.08, bamboo, 8)
    for y in (0.6, 2.75):
        k.rod((-2.3, y, 1.4), (2.3, y, 1.4), 0.07, k.timber, 8)
    for x in (-2.25, 2.25):
        for i in range(17):
            z = -1.35 + i * 0.165
            k.rod((x, 0.1, z), (x, 3.0, z), 0.08, bamboo, 8)
    doorway(k, -1.3, 1.42, 0.06, k.teal[0], bamboo[1])
    k.counter_window(0.75, 1.45, 1.42, 1.95, bamboo[2])
    k.gable(4.6, 3.0, 1.75, 3.0, frond, bamboo[0], 12)
    for z in (-1.75, 1.75):
        for side in (-1, 1):
            for i in range(14):
                t = i / 14
                x, y = side * 2.62 * (1 - t), 2.9 + 1.82 * t
                k.path([(x, y + 0.08, z), (x + side * 0.17, y - 0.28 - 0.06 * (i % 2), z + 0.06)], [0.06, 0.008], frond, 4)
    for i in range(18):
        x = -2.4 + i * 0.28
        k.path([(x, 2.98, 1.9), (x + 0.03, 2.62 - 0.08 * (i % 3), 2.0)], [0.075, 0.008], frond, 4)
    k.sign("TIKI COVE", 0, 3.2, 2.02, 2.3, k.teal[1])
    k.badge(0, 3.95, 1.68, 0.36, k.clayish[1])
    palm(k, 2.85, -0.4, 4.3, 0.35)
    for x in (2.5, -2.1):
        k.rod((x, 0, 2.35), (x, 1.55, 2.35), 0.06, bamboo, 8)
        k.lathe((x, 1.52, 2.35), [(0, 0.07), (0.22, 0.15)], k.timber, 9)
        k.blob((x, 1.88, 2.35), (0.1, 0.19, 0.1), k.honey, 2, 0.2)
    k.plant(3.05, 1.55, 1.0)
    k.crate(2.1, 2.5, 0.42, stocked=True)
    for i in range(3):
        k.blob((0.2 + i * 0.3, 0.2, 2.65), (0.15,) * 3, k.timber, 2, 0.05)


def sunset(k):
    """Sundown: a beach bar painted like the evening sky, with a setting sun on its roof."""
    sky = [tones(f"Sky {i}", c)[0] for i, c in enumerate(("5B3A66", "8E4270", "C4556A", "E5704F", "F09443", "F5B84A"))]
    sand = tones("Dune", "E4CB93", "D9BD82")
    k.lathe((0, 0, 0.3), [(0, 3.3), (0.07, 3.05)], sand[0], 28)
    k.block((0, 1.5, -0.1), (4.7, 2.8, 2.8), k.plank[0], 0.04)
    for i, paint in enumerate(sky):
        y = 2.75 - i * 0.5
        k.block((0, y, 1.33), (4.72, 0.49, 0.07), paint, 0.015)
        for side in (-1, 1):
            k.block((side * 2.37, y, -0.1), (0.07, 0.49, 2.82), paint, 0.015)
    k.block((0, 2.98, -0.1), (5.0, 0.2, 3.1), k.timber, 0.05)
    # The sun sinking behind the roofline, with its rays.
    for radius, depth, paint in ((1.45, 0.0, sky[3]), (1.12, 0.05, sky[4]), (0.8, 0.1, sky[5])):
        half = [(radius * math.cos(i * math.pi / 20), 3.08 + radius * math.sin(i * math.pi / 20)) for i in range(21)]
        shell(k, half, 0.18 + depth, [paint], 0.04)
    for i in range(7):
        a = math.pi * (i + 0.5) / 7
        k.rod((1.62 * math.cos(a), 3.08 + 1.62 * math.sin(a), 0), (1.98 * math.cos(a), 3.08 + 1.98 * math.sin(a), 0),
              0.06, sky[5], 7, 0.02)
    k.badge(0, 3.55, 0.3, 0.38, sky[0], k.milk)
    doorway(k, -1.45, 1.4, 0.06, k.teal[0], k.milk)
    k.counter_window(0.75, 1.45, 1.4, 2.1, k.milk)
    k.sign("SUNDOWN", 0, 2.95, 1.62, 2.3, sky[0])
    for x in (-2.85, 2.85):
        k.rod((x, 0, 2.2), (x, 3.25, 2.2), 0.07, k.timber, 8)
    lights(k, (-2.85, 3.2, 2.2), (2.85, 3.2, 2.2), 0.3, 18)
    for x in (0.1, 0.95, 1.8):
        k.rod((x, 0.06, 2.35), (x, 0.62, 2.35), 0.05, k.timber, 7)
        k.lathe((x, 0.62, 2.35), [(0, 0.2), (0.09, 0.2)], sky[2] if x == 0.95 else sky[4], 14)
    for x, paint in ((-2.25, sky[3]), (-1.3, k.teal[0])):
        chair(k, x, 2.55, paint)
    palm(k, 3.0, -0.5, 3.8, 0.3)
    palm(k, -3.0, -0.7, 3.0, -0.3)
    k.plant(2.75, 1.65, 0.95, pot=sky[1])
    k.plant(-2.75, 1.5, 0.9, pot=sky[0], buds=k.purple)


# ---- The second layer: towers, wings and porches that give each shop its own skyline. ----

def turret(k, x, z, radius, height, paint, tiles, rise=1.3, windows=2):
    k.lathe((x, 0, z), [(0, radius + 0.14), (0.34, radius + 0.1)], k.stone, 14)
    k.lathe((x, 0.34, z), [(0, radius), (height - 0.34, radius)], paint, 14)
    for y in (0.34, height * 0.55, height):
        k.lathe((x, y - 0.07, z), [(0, radius + 0.06), (0.14, radius + 0.06)], k.timber, 14)
    for i in range(windows):
        y = height * 0.33 + i * height * 0.42 * min(1, 2 / windows)
        for a in (math.pi / 2, math.pi / 2 - math.copysign(0.95, x)):
            px, pz = x + math.cos(a) * radius, z + math.sin(a) * radius
            yaw = math.pi / 2 - a
            k.block((px, y, pz), (0.34, 0.56, 0.07), k.cream, 0.14, yaw=yaw)
            k.block((px + math.cos(a) * 0.04, y, pz + math.sin(a) * 0.04), (0.23, 0.44, 0.03), k.honey, 0.1, yaw=yaw)
    round_roof(k, x, height, z, radius + 0.28, rise, tiles)


def pylon(k, x, z, height, paint, roof_mats, clock=False):
    k.block((x, height / 2, z), (0.85, height, 0.85), paint, 0.06)
    for i in range(int(height / 0.32)):
        for side in (-1, 1):
            k.block((x + side * 0.4, 0.18 + i * 0.32, z + 0.4), (0.18 + i % 2 * 0.08, 0.28, 0.12), k.stone, 0.03)
    k.block((x, height + 0.07, z), (1.05, 0.15, 1.05), k.stone, 0.04)
    for dx in (-0.36, 0.36):
        for dz in (-0.36, 0.36):
            k.block((x + dx, height + 0.55, z + dz), (0.13, 0.85, 0.13), paint, 0.03)
    k.blob((x, height + 0.55, z), (0.18, 0.24, 0.18), k.brass, 2, 0.02)
    k.lathe((x, height + 0.98, z), [(0, 0.86), (0.1, 0.86), (0.95, 0.04)], roof_mats, 4, math.pi / 4)
    k.blob((x, height + 2.0, z), (0.09, 0.12, 0.09), k.brass)
    if clock:
        dial(k, x, height - 0.55, z + 0.52, 0.34, k.milk, k.brass)
        for dx, dy in ((0.0, 0.22), (0.15, -0.04)):
            k.rod((x, height - 0.55, z + 0.57), (x + dx, height - 0.55 + dy, z + 0.57), 0.022, k.iron, 5)


def dormer(k, x, y, z, paint, tiles):
    k.block((x, y + 0.3, z - 0.3), (0.75, 0.62, 0.7), paint, 0.04)
    k.window(x, y + 0.3, z + 0.07, 0.38, 0.4, False, False)
    k.gable_wall(x, 0.42, y + 0.6, y + 0.98, z, paint, 0.1)
    k.gable_roof(x, y + 0.56, y + 1.02, 0.52, z - 0.75, z + 0.18, tiles, 3, 0.2)


def vane(k, x, y, z):
    k.rod((x, y, z), (x, y + 0.75, z), 0.028, k.iron, 6)
    k.rod((x - 0.38, y + 0.5, z), (x + 0.38, y + 0.5, z), 0.018, k.iron, 5)
    k.hemp((x, y + 0.82, z), 0.3, [k.brass])
    k.blob((x + 0.42, y + 0.5, z), (0.07, 0.07, 0.03), k.brass, 1)


def cog(k, x, y, z, radius, mats):
    """A great mill gear standing flat against a side wall."""
    for i in range(24):
        a, b = i * math.tau / 24, (i + 1) * math.tau / 24
        k.rod((x, y + radius * math.sin(a), z + radius * math.cos(a)),
              (x, y + radius * math.sin(b), z + radius * math.cos(b)), 0.11, mats, 7)
        if i % 2 == 0:
            k.block((x, y + (radius + 0.14) * math.sin(a), z + (radius + 0.14) * math.cos(a)), (0.2, 0.2, 0.2), mats,
                    0.04, pitch=a)
    for i in range(6):
        a = i * math.tau / 6
        k.rod((x, y, z), (x, y + radius * math.sin(a), z + radius * math.cos(a)), 0.065, mats, 6)
    k.rod((x - 0.2, y, z), (x + 0.2, y, z), 0.2, k.iron, 10)


def parasol(k, x, z, paint, height=2.2):
    k.rod((x, 0, z), (x, height, z), 0.04, k.timber, 7)
    for i in range(10):
        a, b = i * math.tau / 10, (i + 1) * math.tau / 10
        rim = [P(x + math.cos(t) * 0.95, height - 0.3, z + math.sin(t) * 0.95) for t in (a, b)]
        k.c.face([P(x, height + 0.12, z), rim[0], rim[1]], paint if i % 2 else k.milk)
    k.blob((x, height + 0.16, z), (0.06,) * 3, k.brass, 1)


def stairs(k, x0, x1, y1, z, mats):
    steps = int(y1 / 0.24)
    for i in range(steps):
        k.block((x0 + (x1 - x0) * i / steps, 0.12 + i * y1 / steps, z), (0.34, 0.09, 0.62), mats, 0.02)
    k.rod((x0, 0.95, z + 0.33), (x1, y1 + 0.85, z + 0.33), 0.04, k.timber, 7)
    for t in (0.0, 0.5, 1.0):
        x, y = x0 + (x1 - x0) * t, y1 * t
        k.rod((x, y, z + 0.33), (x, y + 0.9, z + 0.33), 0.03, k.timber, 6)


def campfire(k, x, z):
    for i in range(9):
        a = i * math.tau / 9
        k.blob((x + 0.34 * math.cos(a), 0.09, z + 0.34 * math.sin(a)), (0.12, 0.1, 0.12), k.stone, 1, 0.2)
    for i in range(4):
        a = i * math.pi / 4
        k.rod((x - 0.24 * math.cos(a), 0.12, z - 0.24 * math.sin(a)), (x + 0.24 * math.cos(a), 0.2, z + 0.24 * math.sin(a)),
              0.055, k.timber, 7)
    for r, y in ((0.14, 0.3), (0.08, 0.47)):
        k.blob((x, y, z), (r, r * 1.5, r), k.honey, 1, 0.35)


def lookout(k, x, z, paint):
    """A thatched watch hut up on four poles."""
    for dx in (-0.5, 0.5):
        for dz in (-0.4, 0.4):
            k.rod((x + dx * 1.3, 0, z + dz * 1.3), (x + dx, 2.4, z + dz), 0.065, k.timber, 7)
    k.block((x, 2.42, z), (1.4, 0.12, 1.2), k.plank, 0.03)
    k.block((x, 3.0, z - 0.2), (1.0, 1.05, 0.62), paint, 0.05)
    k.window(x, 3.08, z + 0.13, 0.5, 0.4, False, False)
    rail(k, x - 0.65, x + 0.65, 2.48, z + 0.55, k.plank, 0.26)
    pyramid(k, 3.55, 0.9, 0.8, 0.65, k.red, 5, x, z - 0.2)


def annex(k, side, inner, wall, tiles, height=2.2):
    """A low lean-to wing, so a shop sits broad rather than as a narrow box."""
    width, depth = 1.6, 2.7
    x = side * (inner + width / 2)
    front = depth / 2 - 0.1
    k.block((x, height / 2, -0.1), (width, height, depth), wall, 0.05)
    k.block((x - side * width / 4, height + 0.12, -0.1), (width / 2, 0.26, depth), wall, 0.02)
    k.footing(x - width / 2, x + width / 2, -depth / 2 - 0.1, front, 0.3)
    k.block((x + side * width / 2, height / 2, front), (0.16, height, 0.16), k.timber, 0.035)
    k.window(x, 1.25, front + 0.02, 0.75, 0.8, True, True)
    for i in range(6):
        u = -width / 2 + (i + 0.5) * (width + 0.3) / 6
        k.block((x + side * u, height + 0.28 - u * 0.24 + i % 2 * 0.012, -0.1), ((width + 0.3) / 6 + 0.04, 0.11, depth + 0.4),
                tiles, 0.025, roll=-side * 0.235)


def glasshouse(k, side, inner, height=2.25):
    """A glazed wing: clear panes on a stone plinth, with the plants showing through."""
    width, depth = 1.7, 2.6
    x = side * (inner + width / 2)
    front, back = depth / 2 - 0.05, -depth / 2 - 0.05
    k.block((x, 0.24, -0.05), (width, 0.48, depth), k.stone, 0.08)
    for u in (-width / 2, 0.0, width / 2):
        k.block((x + u, (height + 0.48) / 2, front), (0.07, height - 0.48, 0.07), k.milk, 0.015)
    for z in (back, -0.05, front):
        k.block((x + side * width / 2, (height + 0.48) / 2, z), (0.07, height - 0.48, 0.07), k.milk, 0.015)
    for y in (0.5, 1.55, height):
        k.block((x, y, front), (width, 0.07, 0.08), k.milk, 0.015)
        k.block((x + side * width / 2, y, -0.05), (0.08, 0.07, depth), k.milk, 0.015)
    k.c.face([P(x - width / 2, 0.48, front), P(x + width / 2, 0.48, front), P(x + width / 2, height, front),
              P(x - width / 2, height, front)], k.jar)
    edge = x + side * width / 2
    k.c.face([P(edge, 0.48, back), P(edge, 0.48, front), P(edge, height, front), P(edge, height, back)], k.jar)
    ridge = height + 0.75
    wall = x - side * width / 2
    k.c.face([P(wall, ridge, front), P(edge, height, front), P(edge, height, back), P(wall, ridge, back)], k.jar)
    for z in (back, -0.05, front):
        k.rod((wall, ridge, z), (edge, height, z), 0.04, k.milk, 6)
    k.rod((wall, ridge, back), (wall, ridge, front), 0.06, k.milk, 6)
    k.c.face([P(wall, height, front), P(edge, height, front), P(wall, ridge, front)], k.jar)
    for dx, z, size in ((-0.42, -0.35, 0.72), (0.4, 0.45, 0.62), (0.3, -0.7, 0.8)):
        k.plant(x + dx, z, size, 0.48, buds=k.purple if dx < 0 else None)
    k.block((x, 0.86, 0.85), (width - 0.25, 0.06, 0.34), k.plank, 0.012)
    for i in range(3):
        k.jar_of_buds(x - 0.42 + i * 0.42, 0.89, 0.85, 1.2)


def apothecary_more(k):
    turret(k, -2.55, 0.5, 0.72, 3.7, k.milk, k.tile, 1.5)
    vane(k, -2.55, 5.15, 0.5)
    k.lantern(2.45, 2.1, 1.85)
    glasshouse(k, 1, 2.3)
    k.smoke(1.5, 4.55, -0.7)


def deco_more(k):
    for x in (-2.75, 2.75):
        k.block((x, 2.2, 1.0), (0.62, 4.4, 0.62), k.teal[1], 0.05)
        for dx in (-0.16, 0.0, 0.16):
            k.block((x + dx, 2.3, 1.33), (0.06, 4.0, 0.05), k.brass, 0.012)
        for i in range(3):
            k.block((x, 4.5 + i * 0.26, 1.0), (0.66 - i * 0.18, 0.24, 0.66 - i * 0.18), k.milk if i % 2 else k.teal[1], 0.04)
        k.rod((x, 5.1, 1.0), (x, 5.8, 1.0), 0.03, k.brass, 6)
        k.blob((x, 5.85, 1.0), (0.11,) * 3, k.brass)


def lantern_more(k):
    k.block((0, 5.35, 0), (1.5, 0.5, 1.0), k.timber, 0.04)
    k.window(0, 5.38, 0.52, 0.5, 0.3, False, False)
    hip(k, 5.55, k.navy, 1.25, 0.95, 0.24)
    for i, r in enumerate((0.26, 0.2, 0.14)):
        k.lathe((0, 6.55 + i * 0.22, 0), [(0, r), (0.07, r)], k.brass, 12)
    k.rod((0, 6.5, 0), (0, 7.35, 0), 0.035, k.brass, 6)
    for x in (2.55, 3.35):
        k.rod((x, 0, 2.3), (x, 1.9, 2.3), 0.08, k.red, 9)
    k.block((2.95, 1.98, 2.3), (1.4, 0.13, 0.17), k.red, 0.04)
    k.block((2.95, 1.66, 2.3), (1.0, 0.09, 0.11), k.red, 0.03)
    glasshouse(k, -1, 2.35)


def desert_more(k):
    pylon(k, -2.65, 0.6, 3.7, k.clayish[0], k.clayish)
    for side in (-1, 1):
        k.rod((2.55 + side * 0.22, 0, 1.3), (2.45 + side * 0.22, 3.3, 0.9), 0.04, k.timber, 6)
    for i in range(9):
        t = (i + 0.6) / 10
        k.rod((2.33, 3.3 * t, 1.3 - 0.4 * t), (2.77 - 0.1 * t, 3.3 * t, 1.3 - 0.4 * t), 0.028, k.plank, 5)
    k.stack(1.5, -0.8, 2.9, 4.2, k.clayish)


def neon_more(k):
    glasshouse(k, 1, 2.4)
    mint, rose = glow("Mint tube", "4BFFD2", 1.6), glow("Rose tube", "FF629D", 1.6)
    k.block((-2.72, 2.9, 1.2), (0.62, 5.8, 0.55), k.plum[1], 0.14)
    for x in (-3.0, -2.44):
        k.rod((x, 0.3, 1.5), (x, 5.7, 1.5), 0.028, rose, 8)
    for i in range(3):
        k.hemp((-2.72, 4.96 - i * 0.8, 1.52), 0.34, [mint if i != 1 else rose])
    k.rod((-2.72, 5.8, 1.2), (-2.72, 6.7, 1.2), 0.035, k.iron, 6)
    k.blob((-2.72, 6.74, 1.2), (0.09,) * 3, rose, 1)


def alpine_more(k):
    k.block((0, 3.0, 1.85), (2.3, 0.13, 0.62), k.plank, 0.03)
    rail(k, -1.05, 1.05, 3.02, 2.12, k.timber, 0.19)
    for x in (-0.75, 0.0, 0.75):
        k.block((x, 3.14, 2.2), (0.6, 0.15, 0.15), k.plank, 0.03)
        flowers(k, x, -2.2, 3.18, 0, 0.55)
    vane(k, 0, 5.3, 0)


def pavilion_more(k):
    for i in range(16):
        a = i * math.tau / 16
        if abs(math.sin(a)) < 0.75 and math.cos(a) > 0:
            continue
        x, z = 2.72 * math.sin(a), 2.72 * math.cos(a)
        k.lathe((x, 0, z), [(0, 0.16), (0.22, 0.12), (2.5, 0.09), (2.66, 0.17)], k.milk, 10)
    k.lathe((0, 2.62, 0), [(0, 2.9), (0.14, 2.9), (0.3, 2.35)], k.teal, 16, math.pi / 16)
    k.lathe((0, 4.95, 0), [(0, 0.34), (0.3, 0.3)], k.milk, 10)
    k.lathe((0, 5.25, 0), [(0, 0.46), (0.42, 0.03)], k.teal, 10)
    vane(k, 0, 5.6, 0)


def millworks_more(k):
    annex(k, 1, 2.55, k.timber[0], k.iron)
    cog(k, -2.9, 1.6, 0.35, 1.2, k.copper)
    cog(k, -2.9, 3.05, -0.85, 0.55, k.brass)


def seaside_more(k):
    dormer(k, -1.35, 3.0, 1.55, k.milk, k.navy)
    vane(k, -0.6, 4.15, 0)
    k.stack(1.2, -0.7, 3.2, 4.65)


def ember_more(k):
    tower_wing(k, -3.0, 0.62, 2.0, 0.85, k.timber[0], k.tile, 0.8, -1.1)
    k.window(-3.0, 1.15, 0.82, 0.5, 0.6, False, True)
    campfire(k, 3.05, 2.45)
    k.lathe((2.45, 0, 3.0), [(0, 0.2), (0.34, 0.2)], k.timber, 10)
    glasshouse(k, 1, 2.3)
    k.smoke(1.55, 5.4, -0.8)
    k.smoke(3.05, 0.75, 2.45)


def bloom_more(k):
    turret(k, -2.45, 0.6, 0.66, 3.5, k.milk, k.plum, 1.55)
    vane(k, -2.45, 5.0, 0.6)
    k.stack(1.25, -0.7, 3.3, 4.8)


def honeybell_more(k):
    straw = tones("Thatch", "C99E4E", "B5873C", "D8B265", "A67A36")
    dormer(k, -1.3, 3.1, 1.75, k.plaster[0], straw)
    k.lathe((-3.0, 0, 0.6), [(0, 0.55), (0.6, 0.55)], k.stone, 12)
    k.lathe((-3.0, 0.58, 0.6), [(0, 0.42), (0.04, 0.42)], k.ink, 12)
    for side in (-1, 1):
        k.rod((-3.0 + side * 0.47, 0.6, 0.6), (-3.0 + side * 0.47, 1.6, 0.6), 0.06, k.timber, 7)
    k.lathe((-3.0, 1.6, 0.6), [(0, 0.8), (0.65, 0.04)], straw, 10)
    glasshouse(k, 1, 2.25)
    k.stack(1.35, -0.7, 3.2, 4.7)


def snowdrop_more(k):
    snow = tones("Snow", "F4F6F4", "E6EDF0", "FBFAF4")
    for y, r in ((0.38, 0.4), (0.94, 0.28), (1.34, 0.2)):
        k.blob((2.3, y, 2.75), (r, r, r), snow[0], 2, 0.02)
    k.rod((2.3, 1.34, 2.92), (2.38, 1.33, 3.14), 0.04, k.pistil, 6, 0.008)
    for x in (2.23, 2.37):
        k.blob((x, 1.42, 2.93), (0.028,) * 3, k.ink, 1)
    k.lathe((2.3, 1.47, 2.75), [(0, 0.23), (0.04, 0.23), (0.06, 0.14), (0.28, 0.14)], k.ink, 10)
    k.lathe((2.3, 1.05, 2.75), [(0, 0.24), (0.09, 0.23)], k.red, 10)
    dormer(k, -1.4, 3.1, 1.75, k.teal[1], k.navy)
    k.smoke(-1.55, 5.3, -0.7)


def wisteria_more(k):
    glasshouse(k, 1, 2.45)
    k.block((0, 3.85, -1.05), (3.2, 1.5, 1.1), k.stone[3], 0.05)
    for x in (-0.95, 0.0, 0.95):
        k.window(x, 3.9, -0.48, 0.45, 0.75, False, False)
    hip(k, 4.6, k.plum, 1.95, 0.85, 0.2)
    vane(k, 0, 5.55, -1.05)
    k.stack(1.25, -1.1, 4.5, 5.5)


def harbor_more(k):
    annex(k, 1, 2.35, k.navy[0], k.teal)
    pylon(k, -2.8, -0.2, 3.8, k.navy[0], k.teal, True)
    k.stovepipe(1.2, -0.8, 3.4, 4.9)


def bramble_more(k):
    cap = tones("Cap", "B5453A", "C25244", "A73C33")
    k.lathe((-2.6, 0, -0.2), [(0, 0.85), (0.4, 0.66), (3.6, 0.55), (4.1, 0.66)], k.plaster[2], 14)
    k.lathe((-2.6, 4.0, -0.2), [(0, 0.6), (0.02, 1.3), (0.2, 1.35), (0.6, 1.05), (1.05, 0.55), (1.25, 0.05)], cap, 16)
    for i in range(9):
        a = i * 2.3
        k.blob((-2.6 + 1.1 * math.cos(a), 4.55, -0.2 + 1.1 * math.sin(a)), (0.15, 0.09, 0.15), k.milk, 1, 0.05)
    for y in (1.6, 3.05):
        k.rod((-2.6, y, 0.3), (-2.6, y, 0.46), 0.3, k.timber, 16)
        k.rod((-2.6, y, 0.45), (-2.6, y, 0.49), 0.21, k.honey, 16)
    k.stovepipe(1.35, -0.6, 3.6, 5.0)


def brassworks_more(k):
    pylon(k, -2.75, 0.4, 3.6, k.teal[0], k.tile, True)
    k.path([(-2.3, 3.2, 0.4), (-1.75, 3.25, 0.4), (-1.68, 3.5, -0.2)], [0.08] * 3, k.copper, 9)
    k.stovepipe(1.6, -0.9, 3.0, 4.9)


def grove_more(k):
    glasshouse(k, 1, 2.45)
    for x in (-0.75, 0.75):
        for z in (-0.3, 0.8):
            k.rod((x, 3.25, z), (x, 4.75, z), 0.065, k.timber, 7)
    pyramid(k, 4.7, 1.15, 0.95, 0.95, k.tile, 7, 0.0, 0.25)
    lights(k, (-0.75, 4.65, 0.82), (0.75, 4.65, 0.82), 0.14, 7)
    k.lathe((0, 3.28, 0.25), [(0, 0.1), (0.45, 0.08), (0.5, 0.42), (0.56, 0.42)], k.timber, 12)
    k.jar_of_buds(0, 3.85, 0.25, 1.1)
    stairs(k, -3.35, -2.75, 3.0, -0.9, k.plank)
    k.stack(-1.7, -1.0, 3.0, 4.2)


def maison_more(k):
    annex(k, -1, 2.4, k.milk, k.navy, 2.5)
    turret(k, 2.6, -0.4, 0.68, 6.0, k.milk, k.navy, 1.7, 3)
    vane(k, 2.6, 7.65, -0.4)
    for x in (-2.02, -0.74):
        k.lathe((x, 0.14, 2.05), [(0, 0.2), (0.22, 0.13), (2.45, 0.1), (2.62, 0.19), (2.72, 0.19)], k.milk, 12)
    k.block((-1.38, 0.07, 1.95), (1.75, 0.14, 0.62), k.stone, 0.04)
    k.stack(-1.3, -0.9, 5.0, 6.4)


def loft_more(k):
    glasshouse(k, -1, 2.45, 2.4)
    stairs(k, 3.75, 2.35, 2.9, 0.4, k.plank)
    k.rod((-1.9, 5.2, -0.9), (-1.9, 6.3, -0.9), 0.14, k.iron, 10)
    k.lathe((-1.9, 6.28, -0.9), [(0, 0.22), (0.14, 0.03)], k.iron, 10)
    k.smoke(-1.9, 6.55, -0.9)


def lodge_more(k):
    annex(k, 1, 2.15, k.timber[1], k.tile, 2.4)
    dormer(k, -1.45, 5.6, 1.45, k.timber[0], k.tile)
    tower_wing(k, -3.0, 0.62, 2.6, 0.9, k.timber[0], k.tile, 0.9, -1.0)
    k.window(-3.0, 1.35, 0.92, 0.5, 0.7, False, True)
    for side in (-1, 1):
        k.path([(side * 0.1, 6.65, 1.85), (side * 0.45, 6.72, 1.86), (side * 0.7, 7.05, 1.87)],
               [0.055, 0.045, 0.02], k.milk, 6)
    k.smoke(2.75, 7.05, -0.55)


def diner_more(k):
    parasol(k, 2.15, 2.55, k.red[0])
    k.lathe((2.15, 0, 2.55), [(0, 0.08), (0.62, 0.06), (0.65, 0.45), (0.72, 0.45)], k.timber, 12)
    for x in (-3.35, 3.35):
        k.rod((x, 0, 1.7), (x, 3.1, 1.7), 0.05, k.timber, 7)
    lights(k, (-3.35, 3.05, 1.7), (3.35, 3.05, 1.7), 0.45, 20)


def bus_more(k):
    parasol(k, 2.75, 1.9, k.teal[0], 2.4)
    campfire(k, -3.25, 3.0)
    k.block((-0.7, 0.04, 3.05), (2.6, 0.05, 1.2), k.clayish[1], 0.01)
    for i in range(5):
        k.block((-1.7 + i * 0.5, 0.075, 3.05), (0.22, 0.02, 1.2), k.mustard if i % 2 else k.milk, 0.004)


def camper_more(k):
    campfire(k, 3.2, 2.7)


def tiki_more(k):
    lookout(k, -3.15, -1.1, k.plank[0])
    stairs(k, -2.3, -2.75, 2.35, -0.2, k.plank)
    campfire(k, -0.3, 3.0)
    k.lathe((-2.75, 0, 1.75), [(0, 0.16), (0.45, 0.29), (0.9, 0.33)], k.timber, 14)
    k.lathe((-2.75, 0.9, 1.75), [(0, 0.35), (0.07, 0.35)], k.milk, 14)
    k.smoke(-0.3, 0.75, 3.0)


def sunset_more(k):
    parasol(k, 2.6, 2.75, k.pistil, 2.0)
    campfire(k, -0.6, 3.05)
    k.smoke(-0.6, 0.75, 3.05)


# ---- Three more, each built round one big idea. ----

def windmill(k):
    """Tailwind: a stone mill with turning sails over a low shop."""
    k.lathe((0, 0, -0.5), [(0, 2.2), (0.45, 2.05)], k.stone, 12, math.pi / 12)
    k.lathe((0, 0.45, -0.5), [(0, 1.95), (4.7, 1.25)], k.plaster[0], 12, math.pi / 12)
    for y in (0.45, 2.95, 5.1):
        r = 1.95 - 0.7 * (y - 0.45) / 4.7 + 0.08
        k.lathe((0, y - 0.08, -0.5), [(0, r), (0.16, r)], k.timber, 12, math.pi / 12)
    pyramid(k, 5.2, 1.6, 1.6, 1.5, k.red, 9, z=-0.5)
    k.block((0, 1.45, 1.3), (4.4, 2.75, 0.9), k.plaster[2], 0.06)
    k.footing(-2.2, 2.2, 0.85, 1.75, 0.32)
    for x in (-2.2, -0.65, 2.2):
        k.block((x, 1.45, 1.76), (0.16, 2.8, 0.12), k.timber, 0.03)
    k.front(z=1.76, door=-1.42, window=0.72, span=2.1, paint=k.red[0], trim=k.timber[0])
    for row in range(3):
        k.block((0, 3.18 - row * 0.12, 1.3 + row * 0.33), (4.8, 0.09, 0.42), k.red, 0.02, pitch=0.34)
    k.sign("TAILWIND", 0, 3.02, 2.36, 2.3, k.teal[1])
    for x in (-0.55, 0.55):
        k.window(x, 3.75, 1.22, 0.38, 0.5, False, False)
    hub = Vector((0, 5.15, 2.35))
    k.rod((0, 5.15, 0.3), (0, 5.15, 2.45), 0.17, k.timber, 9)
    for turn in range(4):
        a = turn * math.pi / 2 + 0.55
        u, v = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0))
        k.rod(tuple(hub), tuple(hub + u * 2.35), 0.065, k.timber, 7)
        for i in range(7):
            p = hub + u * (0.6 + i * 0.27)
            k.rod(tuple(p), tuple(p + v * 0.62), 0.028, k.plank, 5)
        k.rod(tuple(hub + u * 0.62 + v * 0.62), tuple(hub + u * 2.3 + v * 0.62), 0.028, k.plank, 5)
        back = Vector((0, 0, -0.04))
        sail = [hub + u * 0.66 + v * 0.06 + back, hub + u * 2.26 + v * 0.06 + back,
                hub + u * 2.26 + v * 0.58 + back, hub + u * 0.66 + v * 0.58 + back]
        k.c.face([P(*p) for p in sail], k.milk)
    k.badge(0, 5.15, 2.62, 0.34, k.teal[1])
    annex(k, -1, 2.2, k.plaster[2], k.red)
    glasshouse(k, 1, 2.2)
    k.barrel(2.75, 1.7, 1.3)
    for x, y in ((-2.75, 0.3), (-3.05, 0.3), (-2.9, 0.75)):
        k.blob((x, y, 1.6), (0.26, 0.3, 0.24), k.kraft, 2, 0.1)
    k.plant(3.0, 2.3, 0.95)
    k.plant(-2.9, 2.4, 0.8, buds=k.purple)
    k.stack(-3.0, -0.5, 2.3, 3.7)


def treehouse(k):
    """Canopy: a shop at the foot of a great tree, with a lookout up in its crown."""
    bark = tones("Bark", "6E4A30", "5F3F29", "7C5638")
    k.path([(-0.3, 0, -1.0), (0.0, 1.8, -1.2), (-0.15, 3.6, -1.1), (0.2, 5.3, -1.2)], [1.15, 0.85, 0.7, 0.45], bark, 12)
    for side, high, far in ((-1, 3.7, 2.6), (1, 4.3, 2.5), (-1, 5.0, 1.7), (1, 5.4, 1.4)):
        k.path([(0, high - 0.5, -1.15), (side * far * 0.55, high + 0.25, -1.2), (side * far, high + 0.8, -1.0)],
               [0.34, 0.2, 0.1], bark, 8)
    for x, y, z, r in ((-2.6, 5.0, -1.2, 1.15), (2.55, 5.5, -1.1, 1.2), (-1.3, 6.3, -1.3, 1.25), (0.9, 6.7, -1.2, 1.35),
                       (0.0, 5.7, -2.0, 1.4), (-2.0, 4.0, -2.0, 0.9), (2.2, 4.4, -2.0, 0.95)):
        k.blob((x, y, z), (r, r * 0.72, r * 0.85), k.ivy, 2, 0.22)
        for i in range(14):
            a, b = i * 2.4, i * 0.7
            k.hemp((x + r * math.cos(a) * 0.9, y + r * 0.55 * math.sin(b), z + r * 0.8), 0.34, fingers=5)
    k.block((0.4, 1.4, 0.1), (5.2, 2.75, 2.8), k.plank[0], 0.05)
    k.footing(-2.2, 3.0, -1.3, 1.5, 0.3)
    for z in (-0.6, 0.6):
        k.window(3.02, 1.45, z, 0.55, 0.75, False, False, True)
    for x in (-2.15, -0.3, 2.95):
        k.rod((x, 0, 1.52), (x + 0.05, 2.85, 1.52), 0.11, bark, 9)
    k.front(z=1.5, door=-0.98, window=1.08, span=1.95, paint=k.teal[0], trim=k.timber[0])
    pyramid(k, 2.85, 3.0, 1.75, 0.9, k.tile, 6, 0.4, 0.1)
    k.block((0.55, 3.55, 0.35), (3.3, 0.14, 2.1), k.plank, 0.03)
    k.block((1.05, 4.3, -0.05), (1.8, 1.45, 1.25), k.timber[2], 0.05)
    k.window(1.05, 4.35, 0.6, 0.7, 0.65, True, False)
    pyramid(k, 5.0, 1.25, 0.95, 0.95, k.red, 6, 1.05, -0.05)
    rail(k, -1.05, 2.15, 3.62, 1.36, k.timber, 0.28)
    k.sign("CANOPY", 0.45, 3.12, 2.06, 1.9, k.tile[2])
    k.badge(-1.55, 3.95, 1.45, 0.34)
    stairs(k, 4.5, 3.25, 3.1, 0.7, k.plank)
    lights(k, (-2.6, 4.3, -0.2), (0.2, 4.6, 0.7), 0.4)
    for x, y in ((-2.35, 3.0), (2.9, 3.4)):
        k.rod((x, y + 0.75, -0.7), (x, y, -0.7), 0.012, k.kraft, 4)
        k.blob((x, y - 0.14, -0.7), (0.2, 0.25, 0.2), k.honey, 2, 0.05)
    for x, z, sc in ((-2.55, 1.6, 1.15), (3.0, 1.65, 1.0), (-2.95, 0.4, 0.8)):
        k.plant(x, z, sc)
    k.verge((-2.2, 0.2), (-1.8, 1.4), 6)
    k.stovepipe(-1.5, 0.0, 3.4, 4.5)


def observatory(k):
    """Stargazer: a night-blue tower with a copper dome and telescope beside the shop."""
    k.lathe((-1.9, 0, -0.3), [(0, 1.55), (0.4, 1.45)], k.stone, 12)
    k.lathe((-1.9, 0.4, -0.3), [(0, 1.35), (3.9, 1.3)], k.navy[0], 12)
    for y in (0.4, 2.35, 4.3):
        k.lathe((-1.9, y - 0.08, -0.3), [(0, 1.46), (0.17, 1.46)], k.brass, 12)
    for y in (1.45, 3.3):
        for dx in (-0.55, 0.55):
            k.rod((-1.9 + dx, y, 0.85), (-1.9 + dx, y, 1.04), 0.27, k.brass, 18)
            k.rod((-1.9 + dx, y, 1.03), (-1.9 + dx, y, 1.08), 0.2, k.honey, 18)
    round_roof(k, -1.9, 4.45, -0.3, 1.52, 1.6, [k.copper], True)
    k.rod((-1.9, 5.3, 0.3), (-0.75, 6.55, 1.25), 0.2, k.ink, 12, 0.27)
    for t in (0.55, 0.98):
        k.rod((-1.9 + 1.15 * t, 5.3 + 1.25 * t, 0.3 + 0.95 * t),
              (-1.9 + 1.15 * (t + 0.05), 5.3 + 1.25 * (t + 0.05), 0.3 + 0.95 * (t + 0.05)), 0.31, k.brass, 12)
    k.block((1.05, 1.5, 0.15), (3.7, 2.9, 2.9), k.navy[1], 0.06)
    k.footing(-0.8, 2.9, -1.3, 1.6, 0.32)
    for x in (-0.72, 2.85):
        k.block((x, 1.55, 1.6), (0.2, 3.0, 0.14), k.brass, 0.03)
    k.front(z=1.62, door=-0.02, window=1.82, span=1.5, paint=k.plum[0], trim=k.brass)
    k.block((1.05, 3.02, 0.15), (4.0, 0.18, 3.15), k.milk, 0.05)
    rail(k, -0.8, 2.9, 3.12, 1.62, k.brass, 0.26)
    k.sign("STARGAZER", 1.05, 3.05, 1.84, 2.4, k.navy[2])
    k.badge(-1.9, 2.55, 1.09, 0.34, k.ink, k.brass, k.brass)
    for i in range(16):
        x, y = -0.5 + k.rng.random() * 3.2, 2.35 + k.rng.random() * 0.3
        k.blob((x, y, 1.64), (0.028,) * 3, k.honey, 1)
    for x, s, pot in ((0.3, 0.7, k.navy[0]), (2.3, 0.85, k.plum[0])):
        k.plant(x, -0.2, s, 3.11, pot=pot, buds=k.purple)
    parasol(k, 1.3, 0.2, k.plum[0], 4.6)
    k.plant(3.2, 1.9, 1.05, pot=k.navy[0])
    k.plant(-3.2, 1.6, 0.9, pot=k.plum[0], buds=k.purple)


MORE = {apothecary: apothecary_more, deco: deco_more, lantern: lantern_more, desert: desert_more, neon: neon_more,
        alpine: alpine_more, pavilion: pavilion_more, millworks: millworks_more, seaside: seaside_more,
        ember: ember_more, bloom: bloom_more, honeybell: honeybell_more, snowdrop: snowdrop_more,
        wisteria: wisteria_more, harbor: harbor_more, bramble: bramble_more, brassworks: brassworks_more,
        grove: grove_more, maison: maison_more, loft: loft_more, lodge: lodge_more, diner: diner_more,
        bus: bus_more, camper: camper_more, tiki: tiki_more, sunset: sunset_more}

# (counter window, door); anything unlisted keeps the plain shelf and stone arch.
OPENINGS = {apothecary: ("hood", "arch"), deco: ("arched", "glass"), lantern: ("hood", "noren"),
            desert: ("arched", "arch"), neon: ("shelf", "glass"), alpine: ("hatch", "barn"),
            pavilion: ("shelf", "glass"), millworks: ("arched", "barn"), ember: ("shelf", "barn"),
            honeybell: ("hood", "arch"), snowdrop: ("awning", "arch"), wisteria: ("arched", "glass"),
            harbor: ("shelf", "barn"), bramble: ("arched", "arch"), grove: ("hatch", "barn"),
            maison: ("arched", "glass"), loft: ("shelf", "glass"), lodge: ("shelf", "barn"),
            windmill: ("awning", "arch"), treehouse: ("hatch", "arch"), observatory: ("arched", "glass")}

# Flower beds by the front, as the village gardens have them: (x, z, hue).
BEDS = {apothecary: ((-2.0, 2.15, 2), (2.55, 2.15, 1)), lantern: ((-2.0, 2.2, 0),), desert: ((2.1, 2.2, 3),),
        alpine: ((-1.95, 2.2, 1), (1.7, 2.35, 0)), seaside: ((-2.0, 2.15, 1),), bloom: ((-1.9, 2.15, 2),),
        honeybell: ((-2.05, 2.1, 3), (2.1, 2.15, 0)), wisteria: ((-1.0, 2.6, 2), (1.0, 2.6, 2)),
        brassworks: ((-1.95, 2.15, 3),), grove: ((-2.1, 2.2, 1), (2.1, 2.2, 3)), maison: ((0.75, 2.15, 1),),
        loft: ((-2.05, 2.15, 3),), windmill: ((-2.05, 2.35, 0), (2.0, 2.35, 3)), treehouse: ((-1.9, 2.0, 1),),
        observatory: ((-1.9, 1.55, 2),), bramble: ((-1.85, 2.25, 1),)}


# The first nineteen keep their catalog order; later shops are appended so saved purchases stay put.
MODELS = (apothecary, deco, lantern, desert, diner, neon, alpine, pavilion, millworks, seaside, ember,
          bloom, honeybell, snowdrop, wisteria, harbor, bramble, brassworks, grove, bus, camper,
          maison, loft, lodge, weave, tiki, sunset,
          windmill, treehouse, observatory)
VANS = {diner, bus, camper}


def mirror(k):
    """Turns a van round, so its cab and windscreen face the street view."""
    k.c.points = [(-x, y, z) for x, y, z in k.c.points]
    k.c.faces = [list(face)[::-1] for face in k.c.faces]
    for place in [k.face, *k.emblems]:
        place[1] = -place[1]
    for place in k.chimneys:
        place[0] = -place[0]


def dress(k, build):
    if build in MORE:
        MORE[build](k)
    for x, z, hue in BEDS.get(build, ()):
        flowers(k, x, z, 0, hue, 0.7)
    if build in (tiki, sunset):
        return
    k.forecourt(6.4 if build in VANS else 5.6, 2.55 if build in VANS else 2.0)


def relief(name):
    """A faint board grain on the shared paint. The Library expects a normal map on every storefront."""
    side = 64
    image = bpy.data.images.new("Board grain", side, side, alpha=False)
    image.colorspace_settings.name = "Non-Color"
    pixels = []
    for row in range(side):
        for column in range(side):
            slope = 0.12 * math.cos(math.tau * (5 * column / side + 0.2 * math.sin(math.tau * 2 * row / side)))
            pixels.extend((0.5 - slope / 2, 0.5, 1.0, 1.0))
    image.pixels.foreach_set(pixels)
    image.pack()
    nodes = bpy.data.objects[name].data.materials["Flora paint"].node_tree
    tex, bend = nodes.nodes.new("ShaderNodeTexImage"), nodes.nodes.new("ShaderNodeNormalMap")
    tex.image = image
    nodes.links.new(tex.outputs["Color"], bend.inputs["Color"])
    nodes.links.new(bend.outputs["Normal"], nodes.nodes["Principled BSDF"].inputs["Normal"])


def save_chimneys(smoking):
    path = root / "src/farm/chimneys.json"
    entries = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    entries.update(smoking)
    body = ",\n".join(f"  {json.dumps(name)}: {json.dumps(outlets)}"
                      for name, outlets in sorted(entries.items()) if outlets)
    path.write_text("{\n" + body + "\n}\n", encoding="utf-8", newline="\n")


def save_faces(faces):
    path = root / "src/farm/signs.json"
    lines = path.read_text(encoding="utf-8").rstrip().splitlines()[1:-1]
    entries = {line.split('"')[1]: line.strip().rstrip(",") for line in lines}
    # A rebuilt shop may carry fewer roundels than before.
    for name in [n for n in entries if n.split("-emblem")[0] in faces and "-emblem" in n]:
        del entries[name]
    for name, face in faces.items():
        entries[name] = f"{json.dumps(name)}: {json.dumps(face)}"
    body = ",\n".join("  " + entries[name] for name in sorted(entries))
    path.write_text("{\n" + body + "\n}\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    unknown = set(wanted) - {build.__name__ for build in MODELS}
    if unknown:
        raise ValueError(f"Unknown shops {unknown}")
    faces, smoking = {}, {}
    for seed, build in enumerate(MODELS):
        if wanted and build.__name__ not in wanted:
            continue
        name = "shop-" + build.__name__
        bpy.ops.wm.read_factory_settings(use_empty=True)
        kit = Shop(seed + 201)
        kit.openings = OPENINGS.get(build, kit.openings)
        build(kit)
        dress(kit, build)
        if build in (bus, camper):
            mirror(kit)
        kit.c.build(name)
        texture(kit, name)
        relief(name)
        faces[name] = kit.face
        smoking[name] = kit.chimneys
        for i, face in enumerate(kit.emblems, 1):
            faces[f"{name}-emblem" if i == 1 else f"{name}-emblem-{i}"] = face
        obj = bpy.data.objects[name]
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.export_scene.gltf(filepath=str(assets / "upgrades" / (name + ".glb")), export_format="GLB")
        thumbnail(root / "web/workspace/concepts/upgrades" / (name + ".png"))
    save_faces(faces)
    save_chimneys(smoking)
