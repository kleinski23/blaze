"""Old garden pieces remade, and new ones for the farm and the garden.

`model-fixtures.py` runs this and builds them; it passes in the shared helpers (`math`,
`Vector`, `material`, `glow`, `P`, `leaf`, `bush`, `vine` and `lantern`). Sizes follow
the footprints in `src/farm/yard.rs`.
"""

from contextlib import contextmanager


def paint(name, colour, rough=0.8):
    return material(name, colour, rough)


# Water keeps a material of its own, which the game swaps for `yard_water.wesl`. Parts named
# "Motion ..." are moved by `src/farm/yard_water.rs`.


def liquid(kind):
    colour = {"pool": "4FA8C4", "deep": "23707F", "splash": "DDF2F4", "stream": "A9DCE6"}[kind]
    return paint("Water " + kind, colour, 0.12)


def wet(k, corners, uvs, mat):
    k.c.__dict__.setdefault("uvs", {})[len(k.c.faces)] = uvs
    k.c.face([P(*v) for v in corners], mat)


@contextmanager
def part(k, name, pivot):
    """Faces made inside become an object of their own, turning about `pivot`."""
    whole, k.c = k.c, type(k.c)()
    yield
    whole.__dict__.setdefault("parts", []).append((name, pivot, k.c))
    k.c = whole


def pool(k, centre, radius, kind="pool", sides=24):
    """A round water surface; uv.x runs from the middle (0) to the rim (1)."""
    x, y, z = centre
    mat = liquid(kind)

    def at(i, r):
        a = math.tau * i / sides
        return (x + math.cos(a) * radius * r, y, z + math.sin(a) * radius * r)

    for low, high in ((0.0, 0.55), (0.55, 0.82), (0.82, 1.0)):
        for i in range(sides):
            corners = [at(i, low), at(i + 1, low), at(i + 1, high), at(i, high)]
            uvs = [(low, 0), (low, 0), (high, 0), (high, 0)]
            if not low:
                corners, uvs = corners[1:], uvs[1:]
            wet(k, corners, uvs, mat)


def channel(k, centre, half_x, half_z):
    """A rectangular water surface, its uv.x as for `pool`."""
    cx, y, cz = centre
    mat = liquid("pool")
    xs = [-1, -0.85, -0.5, 0, 0.5, 0.85, 1]
    zs = [-1, -0.6, 0, 0.6, 1]
    for u0, u1 in zip(xs, xs[1:]):
        for v0, v1 in zip(zs, zs[1:]):
            loop = ((u0, v0), (u1, v0), (u1, v1), (u0, v1))
            wet(k, [(cx + u * half_x, y, cz + v * half_z) for u, v in loop],
                [(max(abs(u), abs(v)), 0) for u, v in loop], mat)


def splash(k, centre, radius, sides=16):
    """Rings spreading where water lands; uv is the offset from the middle."""
    x, y, z = centre
    mat = liquid("splash")
    for i in range(sides):
        a, b = math.tau * i / sides, math.tau * (i + 1) / sides
        uvs = [(0, 0), (math.cos(a), math.sin(a)), (math.cos(b), math.sin(b))]
        wet(k, [(x + u * radius, y, z + v * radius) for u, v in uvs], uvs, mat)


def stream(k, start, over, end, radius, sides=6, steps=10):
    """Falling water from `start` through `over` to `end`; uv.x is metres along it."""
    mat = liquid("stream")
    a, m, b = Vector(start), Vector(over), Vector(end)
    bend = m * 2 - (a + b) / 2
    path = [a.lerp(bend, t).lerp(bend.lerp(b, t), t) for t in (i / steps for i in range(steps + 1))]
    rings, run = [], [0.0]
    for i, at in enumerate(path):
        ahead = (path[min(i + 1, steps)] - path[max(i - 1, 0)]).normalized()
        side = ahead.orthogonal().normalized() if not i else (side - ahead * side.dot(ahead)).normalized()
        other = ahead.cross(side)
        thick = radius * (1 + 0.5 * i / steps)
        rings.append([at + (side * math.cos(t) + other * math.sin(t)) * thick
                      for t in (math.tau * n / sides for n in range(sides))])
        if i:
            run.append(run[-1] + (at - path[i - 1]).length)
    for i in range(steps):
        for n in range(sides):
            j = (n + 1) % sides
            u, v, w = n / sides, (n + 1) / sides, run[i + 1]
            wet(k, [rings[i][n], rings[i][j], rings[i + 1][j], rings[i + 1][n]],
                [(run[i], u), (run[i], v), (w, v), (w, u)], mat)


def soil():
    return paint("Soil", "4A2F1F", 0.95)


def straw():
    return [paint("Sprig straw", c) for c in ("D9B45A", "C99E45", "E6C878")]


def tuft(k, x, z, height, stems, bloom, head=0.035, spread=0.09, y=0.0):
    for _ in range(stems):
        dx, dz = k.rng.uniform(-spread, spread), k.rng.uniform(-spread, spread)
        h = height * k.rng.uniform(0.75, 1.15)
        k.rod((x + dx * 0.5, y, z + dz * 0.5), (x + dx, y + h, z + dz), 0.007, k.leaf, 4)
        k.blob((x + dx, y + h, z + dz), (head, head * 1.2, head), bloom, 1, 0.3)
        leaf(k, (x + dx, y + 0.05, z + dz), 0.1, k.leaf)


def circle(k, centre, radius, thick, mats, sides=16, upright=True):
    cx, cy, cz = centre

    def at(i):
        a = math.tau * i / sides
        if upright:
            return (cx, cy + math.sin(a) * radius, cz + math.cos(a) * radius)
        return (cx + math.cos(a) * radius, cy + math.sin(a) * radius, cz)

    for i in range(sides):
        k.rod(at(i), at(i + 1), thick, mats, 6)


def stones(k, y, radius, count, size):
    for i in range(count):
        a = math.tau * i / count
        k.block((math.cos(a) * radius, y, math.sin(a) * radius), size, k.stone, 0.035, yaw=-a)


# Remade.

def fire_pit(k):
    k.lathe((0, 0, 0), [(0, 0.42), (0.025, 0.4)], paint("Ash", "3B332E"), 16)
    stones(k, 0.09, 0.39, 11, (0.14, 0.18, 0.21))
    stones(k, 0.21, 0.39, 11, (0.17, 0.07, 0.23))
    for i in range(5):
        a = math.tau * i / 5 + 0.2
        k.rod((math.cos(a) * 0.29, 0.07, math.sin(a) * 0.29),
              (math.cos(a) * -0.04, 0.3, math.sin(a) * -0.04), 0.055, k.timber, 9, 0.045)
    ember = glow("Lit ember", "FF5A1E", 1.0)
    for _ in range(14):
        k.blob((k.rng.uniform(-0.2, 0.2), 0.05, k.rng.uniform(-0.2, 0.2)), (0.04, 0.025, 0.04), ember, 1, 0.3)
    # The game lights it with the camp's own flame.


def lamp_post(k):
    k.lathe((0, 0, 0), [(0, 0.2), (0.1, 0.18), (0.14, 0.13), (0.3, 0.09)], k.stone, 10)
    k.lathe((0, 0.3, 0), [(0, 0.09), (0.08, 0.055), (1.55, 0.042), (1.6, 0.065), (1.66, 0.03)], k.iron, 10)
    for y in (0.52, 1.2):
        k.lathe((0, y, 0), [(0, 0.062), (0.035, 0.062)], k.brass, 10)
    k.path([(0, 1.78, 0), (0, 2.14, 0.02), (0, 2.26, 0.16), (0, 2.22, 0.32)], [0.028] * 4, k.iron, 7)
    k.path([(0, 1.86, 0), (0, 2.0, 0.17), (0, 2.12, 0.1), (0, 2.05, 0.05)], [0.012] * 4, k.iron, 5)
    k.rod((0, 2.22, 0.32), (0, 2.13, 0.32), 0.01, k.iron, 5)
    lantern(k, (0, 1.98, 0.32), 1.8)


def picnic_table(k):
    """2 by 2: planks on crossed legs, a checked cloth and lunch."""
    for i in range(5):
        k.block((0, 0.76, -0.34 + i * 0.17), (1.8, 0.06, 0.155), k.plank, 0.014)
    for x in (-0.66, 0.66):
        for side in (-1, 1):
            k.rod((x, 0.73, side * 0.2), (x, 0.03, side * 0.66), 0.05, k.timber, 7)
        k.block((x, 0.42, 0), (0.09, 0.08, 1.56), k.timber, 0.018)
        k.block((x, 0.7, 0), (0.09, 0.07, 0.8), k.timber, 0.018)
    for side in (-1, 1):
        for i in range(2):
            k.block((0, 0.47, side * (0.64 + i * 0.15)), (1.8, 0.055, 0.14), k.plank, 0.014)
    red, white = paint("Cloth red", "B9473A"), paint("Cloth cream", "F1E6CC")
    for i in range(5):
        for j in range(5):
            k.block((-0.2 + i * 0.1, 0.795, -0.2 + j * 0.1), (0.1, 0.01, 0.1), red if (i + j) % 2 else white, 0.001)
    wicker = straw()[1]
    k.lathe((-0.02, 0.8, 0), [(0, 0.1), (0.08, 0.13), (0.1, 0.12)], wicker, 12)
    k.path([(-0.13, 0.9, 0), (-0.02, 1.02, 0), (0.09, 0.9, 0)], [0.012] * 3, wicker, 6)
    for dx, colour in ((-0.06, "C8372D"), (0.03, "E0A52E"), (-0.01, "7FA33A")):
        k.blob((dx, 0.9, dx * 0.7), (0.045, 0.045, 0.045), paint("Fruit " + colour, colour, 0.4), 2, 0.05)
    k.lathe((0.5, 0.79, 0.1), [(0, 0.06), (0.16, 0.05), (0.2, 0.03), (0.23, 0.035)], k.teal[0], 12)
    for x, z in ((-0.55, 0.16), (-0.5, -0.18), (0.55, -0.2)):
        k.lathe((x, 0.79, z), [(0, 0.045), (0.09, 0.055)], k.cream, 10)


def parasol_table(k):
    """2 by 2: a cafe table under a scalloped canvas parasol, with two chairs."""
    k.lathe((0, 0, 0), [(0, 0.27), (0.04, 0.26), (0.07, 0.08)], k.iron, 14)
    k.rod((0, 0.05, 0), (0, 0.74, 0), 0.045, k.iron, 9)
    k.lathe((0, 0.74, 0), [(0, 0.5), (0.04, 0.52), (0.06, 0.49)], k.plank[0], 22)
    k.rod((0, 0.8, 0), (0, 2.12, 0), 0.025, k.timber, 8)
    canvas = [paint("Canvas terracotta", "C4603F", 0.9), paint("Canvas cream", "F0E2C2", 0.9)]
    top, rim, n = 2.14, 1.76, 12
    for i in range(n):
        a, b = math.tau * i / n, math.tau * (i + 1) / n
        cloth = canvas[i % 2]
        low = [(math.cos(t) * r, y, math.sin(t) * r)
               for t, r, y in ((a, 0.95, rim), ((a + b) / 2, 0.93, rim + 0.04), (b, 0.95, rim))]
        apex = P(0, top, 0)
        drop = [P(x, y - 0.11, z) for x, y, z in low]
        high = [P(*v) for v in low]
        k.c.face([apex, high[1], high[0]], cloth)
        k.c.face([apex, high[2], high[1]], cloth)
        k.c.face([high[0], high[1], drop[1]], cloth)
        k.c.face([high[1], high[2], drop[1]], cloth)
        k.rod((0, top - 0.04, 0), (math.cos(a) * 0.93, rim - 0.01, math.sin(a) * 0.93), 0.008, k.timber, 4)
    k.blob((0, top + 0.06, 0), (0.05, 0.07, 0.05), k.brass, 2, 0)
    for side in (-1, 1):
        x = side * 0.76
        k.lathe((x, 0.44, 0), [(0, 0.2), (0.05, 0.21)], k.teal[0], 14)
        for dx in (-0.13, 0.13):
            for dz in (-0.13, 0.13):
                k.rod((x + dx, 0, dz), (x + dx * 0.8, 0.44, dz * 0.8), 0.022, k.iron, 6)
        back = x + side * 0.17
        for dz in (-0.14, 0.14):
            k.rod((back, 0.46, dz), (back + side * 0.06, 0.92, dz), 0.018, k.iron, 6)
        for y in (0.72, 0.86):
            k.block((back + side * 0.045, y, 0), (0.035, 0.08, 0.34), k.teal, 0.012)
    k.lathe((0.14, 0.8, 0.1), [(0, 0.05), (0.14, 0.04), (0.17, 0.022), (0.2, 0.028)], k.cream, 10)
    for x, z in ((-0.2, 0.05), (0.05, -0.24)):
        k.lathe((x, 0.8, z), [(0, 0.032), (0.09, 0.045)], paint("Lemonade", "F0C04A", 0.2), 9)


def wheelbarrow(k):
    """1 by 2: a tin tray of soil and seedlings on a spoked wheel at the front."""
    circle(k, (0, 0.24, 0.52), 0.21, 0.035, k.iron)
    for i in range(8):
        a = math.tau * i / 8
        k.rod((0, 0.24, 0.52), (0, 0.24 + math.sin(a) * 0.2, 0.52 + math.cos(a) * 0.2), 0.012, k.silver, 5)
    k.rod((-0.12, 0.24, 0.52), (0.12, 0.24, 0.52), 0.028, k.brass, 8)
    tin = paint("Silver tin green", "5F8A76", 0.45)
    bottom = [(-0.2, 0.36, -0.22), (0.2, 0.36, -0.22), (0.2, 0.36, 0.3), (-0.2, 0.36, 0.3)]
    rim = [(-0.36, 0.66, -0.4), (0.36, 0.66, -0.4), (0.32, 0.66, 0.56), (-0.32, 0.66, 0.56)]
    k.c.face([P(*v) for v in bottom], tin)
    for i in range(4):
        j = (i + 1) % 4
        k.c.face([P(*bottom[i]), P(*bottom[j]), P(*rim[j]), P(*rim[i])], tin)
        k.rod(rim[i], rim[j], 0.022, k.silver, 7)
    k.blob((0, 0.62, 0.07), (0.28, 0.1, 0.4), soil(), 2, 0.18)
    for x, z in ((-0.14, -0.12), (0.12, 0.04), (-0.06, 0.26), (0.14, -0.22)):
        tuft(k, x, z, 0.14, 2, k.bloom, 0.022, 0.04, 0.68)
    for side in (-1, 1):
        x = side * 0.22
        k.path([(side * 0.08, 0.24, 0.52), (x, 0.38, 0.1), (x * 1.3, 0.58, -0.38), (x * 1.35, 0.7, -0.74)],
               [0.028] * 4, k.timber[2], 7)
        k.rod((x * 1.35, 0.7, -0.74), (x * 1.35, 0.72, -0.9), 0.038, k.iron, 8)
        k.rod((x, 0.38, -0.12), (x * 1.2, 0.02, -0.3), 0.022, k.iron, 6)


def scarecrow(k):
    """2 by 1: sacking head, a patched shirt stuffed with straw and a wide hat."""
    shirt, patch = paint("Shirt blue", "4C6E8C", 0.95), paint("Patch red", "B4533F", 0.95)
    sack, hat = paint("Sacking", "C9AA7A", 0.95), straw()
    k.lathe((0, 0, 0), [(0, 0.16), (0.05, 0.1)], k.stone, 9)
    k.rod((0, 0, 0), (0, 1.25, 0), 0.045, k.timber, 7)
    k.rod((-0.72, 1.2, 0), (0.72, 1.2, 0), 0.032, k.timber, 7)
    k.lathe((0, 0.72, 0), [(0, 0.19), (0.2, 0.17), (0.46, 0.21), (0.56, 0.09)], shirt, 9)
    k.lathe((0, 0.7, 0), [(0, 0.205), (0.07, 0.2)], k.timber[0], 9)
    k.block((0.07, 0.95, 0.19), (0.11, 0.11, 0.02), patch, 0.004, roll=0.2)
    k.block((-0.03, 1.1, 0.2), (0.035, 0.035, 0.02), k.brass, 0.006)
    legs = paint("Trousers", "6B5334", 0.95)
    for side in (-1, 1):
        k.path([(side * 0.14, 1.22, 0), (side * 0.38, 1.18, 0), (side * 0.56, 1.17, 0)],
               [0.11, 0.085, 0.07], shirt, 8)
        for _ in range(12):
            tip = (side * k.rng.uniform(0.66, 0.78), 1.17 + k.rng.uniform(-0.1, 0.06), k.rng.uniform(-0.08, 0.08))
            k.rod((side * 0.55, 1.17, 0), tip, 0.008, hat, 4)
        k.path([(side * 0.08, 0.74, 0), (side * 0.13, 0.5, 0.02), (side * 0.15, 0.3, 0.04)],
               [0.085, 0.075, 0.06], legs, 8)
        for _ in range(8):
            tip = (side * 0.15 + k.rng.uniform(-0.07, 0.07), 0.16, k.rng.uniform(-0.03, 0.11))
            k.rod((side * 0.15, 0.3, 0.04), tip, 0.008, hat, 4)
    k.blob((0, 1.44, 0), (0.17, 0.18, 0.16), sack, 3, 0.04)
    k.lathe((0, 1.27, 0), [(0, 0.09), (0.04, 0.085)], patch, 9)
    for x in (-0.06, 0.06):
        k.blob((x, 1.47, 0.155), (0.022, 0.022, 0.012), k.iron, 1, 0)
    k.path([(-0.07, 1.39, 0.15), (0, 1.36, 0.165), (0.07, 1.39, 0.15)], [0.008] * 3, k.iron, 4)
    k.lathe((0, 1.56, 0), [(0, 0.34), (0.025, 0.31), (0.04, 0.17), (0.17, 0.12), (0.2, 0.02)], hat[0], 16)
    k.lathe((0, 1.6, 0), [(0, 0.162), (0.05, 0.148)], patch, 16)
    k.blob((0.62, 1.29, 0), (0.06, 0.055, 0.1), k.iron, 2, 0)
    k.blob((0.62, 1.34, 0.08), (0.042, 0.042, 0.042), k.iron, 2, 0)
    k.block((0.62, 1.33, 0.135), (0.02, 0.018, 0.045), k.brass, 0.004)


def birdbath(k):
    k.lathe((0, 0, 0), [(0, 0.26), (0.07, 0.25), (0.09, 0.19), (0.16, 0.13), (0.3, 0.09), (0.58, 0.075),
                        (0.66, 0.11), (0.7, 0.16), (0.79, 0.37), (0.85, 0.39), (0.86, 0.34)], k.stone[1], 18)
    pool(k, (0, 0.868, 0), 0.34)
    k.lathe((0, 0.83, 0), [(0, 0.07), (0.07, 0.045), (0.09, 0.02)], k.stone[0], 10)
    k.blob((0, 0.94, 0), (0.026, 0.026, 0.026), k.brass, 1, 0)
    for i in range(5):
        a = math.tau * i / 5 + 0.3
        x, z = math.cos(a), math.sin(a)
        stream(k, (0, 0.945, 0), (x * 0.09, 1.05, z * 0.09), (x * 0.19, 0.87, z * 0.19), 0.009, 5, 8)
        splash(k, (x * 0.19, 0.872, z * 0.19), 0.085)
    for x, z, turn, colour in ((0.31, 0.1, 0.5, "C9573C"), (-0.2, 0.28, 2.4, "4E79A8")):
      with part(k, "Motion bob", (x, 0.9, z)):
        feathers = paint("Feather " + colour, colour, 0.7)
        k.blob((x, 0.93, z), (0.065, 0.055, 0.065), feathers, 2, 0.04)
        dx, dz = math.cos(turn), math.sin(turn)
        k.blob((x + dx * 0.055, 0.995, z + dz * 0.055), (0.038, 0.038, 0.038), feathers, 2, 0)
        k.rod((x + dx * 0.085, 0.99, z + dz * 0.085), (x + dx * 0.125, 0.985, z + dz * 0.125),
              0.012, k.brass, 5, 0.002)
        k.rod((x - dx * 0.05, 0.94, z - dz * 0.05), (x - dx * 0.15, 0.98, z - dz * 0.15), 0.022, feathers, 5, 0.004)
    for _ in range(24):
        a = k.rng.uniform(0, math.tau)
        leaf(k, (math.cos(a) * 0.24, k.rng.uniform(0.04, 0.2), math.sin(a) * 0.24), 0.09, k.ivy)


def sundial(k):
    k.block((0, 0.05, 0), (0.54, 0.1, 0.54), k.stone, 0.025)
    k.block((0, 0.13, 0), (0.4, 0.07, 0.4), k.stone, 0.025)
    k.lathe((0, 0.16, 0), [(0, 0.13), (0.05, 0.1), (0.52, 0.085), (0.58, 0.13)], k.stone[1], 8)
    k.lathe((0, 0.74, 0), [(0, 0.3), (0.05, 0.3)], k.stone[3], 24)
    k.lathe((0, 0.79, 0), [(0, 0.27), (0.018, 0.265)], k.brass, 24)
    for i in range(12):
        a = math.tau * i / 12
        k.block((math.cos(a) * 0.21, 0.815, math.sin(a) * 0.21), (0.055, 0.008, 0.014), k.iron, 0.001, yaw=-a)
    for x in (-0.008, 0.008):
        k.c.face([P(x, 0.81, -0.2), P(x, 0.81, 0.16), P(x, 1.02, -0.2)], k.iron)
    tuft(k, 0.26, 0.2, 0.2, 5, k.bloom)


def garden_well(k):
    """2 by 2: a stone shaft, a shingled roof on two posts, winch, rope and bucket."""
    for row, y in enumerate((0.1, 0.28, 0.46)):
        for i in range(14):
            a = math.tau * (i + row * 0.5) / 14
            k.block((math.cos(a) * 0.56, y, math.sin(a) * 0.56), (0.17, 0.17, 0.23), k.stone, 0.035, yaw=-a)
    stones(k, 0.59, 0.56, 12, (0.24, 0.08, 0.31))
    pool(k, (0, 0.4, 0), 0.47)
    splash(k, (0.02, 0.405, 0.08), 0.2)
    for x in (-0.66, 0.66):
        k.block((x, 0.95, 0), (0.12, 1.9, 0.12), k.timber, 0.022)
        for side in (-1, 1):
            k.rod((x, 1.5, 0), (x, 1.82, side * 0.3), 0.032, k.timber, 6)
    k.rod((-0.66, 1.38, 0), (0.66, 1.38, 0), 0.055, k.plank, 10)
    rope = straw()[1]
    k.rod((-0.14, 1.38, 0), (0.14, 1.38, 0), 0.07, rope, 10)
    k.path([(0.72, 1.38, 0), (0.82, 1.38, 0), (0.82, 1.24, 0), (0.9, 1.24, 0)], [0.022] * 4, k.iron, 6)
    with part(k, "Motion sway", (0, 1.38, 0.06)):
        k.rod((0, 1.32, 0.06), (0, 0.95, 0.06), 0.012, rope, 5)
        k.barrel(0, 0.06, 0.42, 0.72)
        k.path([(-0.09, 0.92, 0.06), (0, 0.99, 0.06), (0.09, 0.92, 0.06)], [0.011] * 3, k.iron, 5)
    k.gable_roof(0, 1.88, 2.4, 0.62, -0.82, 0.82, k.red, 5, 0.24)


def hammock(k):
    """2 by 1: striped canvas slung between two leaning posts."""
    cloth = [paint("Canvas " + c, c, 0.95) for c in ("C4603F", "F0E2C2", "3E7A72", "EFE0BF")]
    for side in (-1, 1):
        k.rod((side * 0.86, 0, 0), (side * 0.93, 1.02, 0), 0.06, k.timber, 9, 0.048)
        k.blob((side * 0.93, 1.05, 0), (0.06, 0.05, 0.06), k.brass, 2, 0)
        for dz in (-1, 1):
            k.rod((side * 0.87, 0.5, 0), (side * 0.72, 0.0, dz * 0.24), 0.028, k.timber, 6)

    with part(k, "Motion sway", (0, 0.9, 0)):
        def bed(t, v):
            sag = math.sin(t * math.pi)
            return (-0.66 + 1.32 * t, 0.62 - 0.24 * sag + 0.07 * v * v, v * (0.2 + 0.14 * sag))

        for i in range(16):
            for j in range(8):
                u0, u1, v0, v1 = i / 16, (i + 1) / 16, j / 4 - 1, (j + 1) / 4 - 1
                k.c.face([P(*bed(u0, v0)), P(*bed(u1, v0)), P(*bed(u1, v1)), P(*bed(u0, v1))], cloth[j % 4])
        rope = straw()[1]
        for side, t in ((-1, 0), (1, 1)):
            for j in range(9):
                k.rod(bed(t, j / 4 - 1), (side * 0.9, 0.9, 0), 0.006, rope, 4)
            k.rod(bed(t, -1), bed(t, 1), 0.026, k.plank, 8)
        k.blob((-0.34, 0.5, 0), (0.16, 0.07, 0.19), paint("Pillow", "E7C46A", 0.95), 3, 0.03)


def swing_bench(k):
    """2 by 1: a slatted seat hung on chains from an A-frame under a little canopy."""
    for x in (-0.86, 0.86):
        for side in (-1, 1):
            k.rod((x, 0, side * 0.38), (x, 1.68, side * 0.05), 0.048, k.timber, 7)
        k.rod((x, 0.55, -0.27), (x, 0.55, 0.27), 0.03, k.timber, 6)
    k.block((0, 1.7, 0), (1.92, 0.1, 0.11), k.timber, 0.022)
    teal = paint("Canvas teal", "3E7A72", 0.9)
    for i in range(10):
        k.block((-0.81 + i * 0.18, 1.83, 0.02), (0.17, 0.035, 0.66), teal if i % 2 else k.cream, 0.008, pitch=0.12)
    with part(k, "Motion sway", (0, 1.68, 0)):
        for i in range(4):
            k.block((0, 0.5, -0.13 + i * 0.11), (1.36, 0.045, 0.095), k.plank, 0.012)
        for i in range(3):
            k.block((0, 0.66 + i * 0.13, -0.22 - i * 0.022), (1.36, 0.1, 0.035), k.plank, 0.012)
        for x in (-0.68, 0.68):
            k.block((x, 0.66, -0.03), (0.08, 0.045, 0.44), k.timber, 0.014)
            k.rod((x, 0.5, 0.15), (x, 0.66, 0.15), 0.025, k.timber, 6)
            for z in (-0.16, 0.14):
                for i in range(14):
                    t = i / 14
                    k.blob((x, 0.68 + t * 0.98, z * (1 - t)), (0.016, 0.042, 0.016), k.iron, 1, 0)
        for x, colour in ((-0.42, "C4603F"), (0.4, "E7C46A")):
            k.block((x, 0.66, -0.13), (0.3, 0.27, 0.11), paint("Cushion " + colour, colour, 0.95), 0.05, roll=x * 0.3)


def mailbox(k):
    k.block((0, 0.5, 0), (0.11, 1.0, 0.11), k.timber, 0.022)
    k.rod((0, 0.68, 0), (0, 0.98, 0.2), 0.03, k.timber, 6)
    enamel = paint("Silver enamel red", "B04A36", 0.35)
    k.block((0, 1.02, 0.04), (0.3, 0.05, 0.48), k.plank, 0.012)
    k.block((0, 1.14, 0.04), (0.27, 0.2, 0.44), enamel, 0.02)
    k.rod((0, 1.23, -0.18), (0, 1.23, 0.26), 0.135, enamel, 18)
    k.block((0, 1.18, 0.268), (0.22, 0.2, 0.012), k.iron, 0.006)
    k.blob((0, 1.24, 0.285), (0.022, 0.022, 0.014), k.brass, 1, 0)
    k.block((0.155, 1.3, -0.02), (0.015, 0.24, 0.03), k.brass, 0.004)
    k.block((0.158, 1.39, 0.04), (0.012, 0.09, 0.13), k.cream, 0.004)
    k.block((0.02, 1.15, 0.29), (0.13, 0.085, 0.008), k.cream, 0.002, roll=0.15)
    tuft(k, 0.12, 0.08, 0.3, 6, k.bloom)
    tuft(k, -0.14, -0.04, 0.22, 4, k.bloom)


def topiary(k):
    k.lathe((0, 0, 0), [(0, 0.17), (0.28, 0.24), (0.29, 0.27), (0.35, 0.27), (0.36, 0.22)], k.clay, 14)
    k.lathe((0, 0.34, 0), [(0, 0.21), (0.02, 0.03)], soil(), 14)
    k.rod((0, 0.34, 0), (0, 1.5, 0), 0.03, k.timber, 7)
    for y, r in ((0.66, 0.27), (1.1, 0.2), (1.45, 0.13)):
        bush(k, (0, y, 0), (r, r * 0.82, r), int(1500 * r * r) + 40)


def planter_box(k):
    for x in (-0.36, 0.36):
        for z in (-0.19, 0.19):
            k.block((x, 0.2, z), (0.08, 0.4, 0.08), k.timber, 0.015)
    for y in (0.13, 0.24, 0.35):
        for z in (-0.19, 0.19):
            k.block((0, y, z), (0.68, 0.095, 0.035), k.plank, 0.01)
        for x in (-0.36, 0.36):
            k.block((x, y, 0), (0.035, 0.095, 0.32), k.plank, 0.01)
    k.blob((0, 0.37, 0), (0.33, 0.05, 0.17), soil(), 2, 0.15)
    for i in range(6):
        tuft(k, -0.27 + i * 0.108, k.rng.uniform(-0.07, 0.07), 0.2, 4, k.bloom, 0.032, 0.06, 0.38)
    for _ in range(14):
        leaf(k, (k.rng.uniform(-0.34, 0.34), 0.36, 0.22), 0.09, k.ivy)


def log_bench(k):
    bark, cut = k.timber[1], paint("Plank endgrain", "D3AC72")
    for x in (-0.58, 0.58):
        k.lathe((x, 0, 0), [(0, 0.17), (0.28, 0.14)], bark, 11)
    for y, z, r in ((0.4, 0.04, 0.15), (0.7, -0.22, 0.1)):
        k.rod((-0.86, y, z), (0.86, y, z), r, bark, 13)
        for side in (-1, 1):
            for n, (size, mat) in enumerate(((0.86, cut), (0.52, k.plank[1]), (0.18, cut))):
                end = side * (0.862 + n * 0.003)
                k.rod((side * 0.855, y, z), (end, y, z), r * size, mat, 13)
    for x in (-0.6, 0.6):
        k.rod((x, 0.3, -0.14), (x, 0.74, -0.23), 0.05, bark, 8)
    for _ in range(30):
        k.blob((k.rng.uniform(-0.8, -0.3), 0.55, k.rng.uniform(-0.02, 0.1)), (0.045, 0.012, 0.045), k.ivy, 1, 0.4)


def cold_frame(k):
    for z, h in ((-0.3, 0.42), (0.3, 0.26)):
        k.block((0, h / 2, z), (0.82, h, 0.07), k.plank, 0.016)
    for x in (-0.41, 0.41):
        k.block((x, 0.16, 0), (0.06, 0.32, 0.6), k.plank, 0.016)
    k.blob((0, 0.14, 0), (0.36, 0.05, 0.25), soil(), 2, 0.12)
    for i in range(12):
        tuft(k, -0.28 + (i % 4) * 0.19, -0.14 + (i // 4) * 0.14, 0.07, 2, k.leaf, 0.028, 0.02, 0.17)
    for side in (-1, 1):
        x = side * 0.21
        for dx in (-0.19, 0, 0.19):
            k.rod((x + dx, 0.71, -0.29), (x + dx, 0.43, 0.3), 0.016, k.cream, 6)
        for z, y in ((-0.29, 0.71), (0.3, 0.43)):
            k.rod((x - 0.19, y, z), (x + 0.19, y, z), 0.02, k.cream, 6)
        k.rod((x, 0.43, -0.29), (x, 0.71, -0.29), 0.01, k.iron, 5)


# New on the farm.

def hay_bales(k):
    """2 by 1."""
    hay, twine = straw(), paint("Black twine", "6E4A2A")
    for x, y, z, yaw in ((-0.42, 0.2, 0.05, 0.08), (0.42, 0.2, -0.04, -0.12), (0.02, 0.58, 0.0, 0.3)):
        k.block((x, y, z), (0.74, 0.38, 0.48), hay, 0.07, yaw=yaw)
        along, across = (math.cos(yaw), -math.sin(yaw)), (math.sin(yaw), math.cos(yaw))
        for d in (-0.2, 0.2):
            k.block((x + along[0] * d, y, z + along[1] * d), (0.022, 0.392, 0.492), twine, 0.004, yaw=yaw)
        for _ in range(90):
            u, v, h = k.rng.uniform(-0.36, 0.36), k.rng.choice((-0.245, 0.245)), k.rng.uniform(-0.17, 0.19)
            at = (x + along[0] * u + across[0] * v, y + h, z + along[1] * u + across[1] * v)
            k.rod(at, [c + k.rng.uniform(-0.07, 0.07) for c in at], 0.005, hay, 3)


def beehive(k):
    for x in (-0.22, 0.22):
        for z in (-0.19, 0.19):
            k.block((x, 0.12, z), (0.07, 0.24, 0.07), k.timber, 0.012)
    k.block((0, 0.27, 0), (0.6, 0.06, 0.54), k.plank, 0.014)
    boxes = [paint("Cream hive", c, 0.85) for c in ("F0E2BE", "E6D2A2")]
    for i in range(3):
        k.block((0, 0.4 + i * 0.2, 0), (0.5, 0.19, 0.45), boxes[i % 2], 0.02)
        k.block((0, 0.42 + i * 0.2, 0.23), (0.14, 0.035, 0.01), k.timber[0], 0.003)
    k.block((0, 0.31, 0.27), (0.34, 0.025, 0.1), k.plank, 0.006)
    k.gable_roof(0, 0.92, 1.14, 0.34, -0.3, 0.3, k.red, 3, 0.2)
    bee = paint("Bee gold", "E8B22C", 0.5)
    for _ in range(9):
        a = k.rng.uniform(0, math.tau)
        r = k.rng.uniform(0.3, 0.42)
        x, y, z = math.cos(a) * r, k.rng.uniform(0.4, 1.1), math.sin(a) * r
        k.blob((x, y, z), (0.022, 0.018, 0.028), bee, 1, 0)
        k.blob((x, y + 0.022, z), (0.02, 0.004, 0.014), k.cream, 1, 0)
    tuft(k, 0.32, 0.26, 0.2, 5, k.bloom)


def compost_bin(k):
    for x in (-0.36, 0.36):
        for z in (-0.3, 0.3):
            k.block((x, 0.36, z), (0.07, 0.72, 0.07), k.timber, 0.014)
    for i in range(5):
        y = 0.09 + i * 0.14
        k.block((0, y, -0.3), (0.7, 0.09, 0.035), k.plank, 0.01)
        for x in (-0.36, 0.36):
            k.block((x, y, 0), (0.035, 0.09, 0.56), k.plank, 0.01)
        if i < 2:
            k.block((0, y, 0.3), (0.7, 0.09, 0.035), k.plank, 0.01)
    k.blob((0, 0.34, 0), (0.32, 0.17, 0.27), paint("Compost", "46301F"), 3, 0.22)
    for i in range(34):
        at = (k.rng.uniform(-0.27, 0.27), k.rng.uniform(0.44, 0.52), k.rng.uniform(-0.22, 0.22))
        if i % 3:
            leaf(k, at, 0.09, k.leaf)
        else:
            k.blob(at, (0.035, 0.02, 0.035), k.bloom, 1, 0.3)
    k.rod((0.24, 0.3, 0.1), (0.46, 1.0, 0.2), 0.022, k.timber, 7)
    k.rod((0.4, 0.98, 0.2), (0.52, 1.02, 0.2), 0.022, k.timber, 7)


def rain_barrel(k):
    k.lathe((0, 0, 0), [(0, 0.3), (0.08, 0.28)], k.stone, 10)
    k.barrel(0, 0, 1.45, 0.08)
    pool(k, (0, 0.848, 0), 0.26)
    stream(k, (-0.16, 1.04, -0.05), (-0.11, 0.99, -0.035), (-0.08, 0.855, -0.025), 0.018)
    splash(k, (-0.08, 0.853, -0.025), 0.15)
    k.path([(0, 0.3, 0.33), (0, 0.3, 0.42), (0, 0.24, 0.45)], [0.025] * 3, k.brass, 8)
    k.path([(-0.3, 1.45, -0.1), (-0.3, 1.2, -0.1), (-0.16, 1.04, -0.05)], [0.045] * 3, k.iron, 9)
    k.rod((-0.34, 0, -0.1), (-0.3, 1.45, -0.1), 0.03, k.iron, 7)
    k.lathe((0.36, 0, 0.18), [(0, 0.09), (0.2, 0.11)], k.silver, 12)
    pool(k, (0.36, 0.203, 0.18), 0.095, sides=12)
    k.path([(0.27, 0.19, 0.18), (0.36, 0.3, 0.18), (0.45, 0.19, 0.18)], [0.009] * 3, k.iron, 5)


def tool_rack(k):
    """2 by 1."""
    for x in (-0.78, 0.78):
        k.block((x, 0.62, -0.1), (0.1, 1.24, 0.1), k.timber, 0.02)
        k.block((x, 0.035, -0.02), (0.14, 0.07, 0.42), k.timber, 0.014)
    for y in (0.34, 0.98):
        k.block((0, y, -0.1), (1.66, 0.1, 0.06), k.plank, 0.015)
    k.block((0, 1.265, -0.08), (1.76, 0.03, 0.36), k.timber[1], 0.008, pitch=0.25)
    for row in range(4):
        for i in range(13):
            # Overlapping tiles, each row set half a tile over.
            x = (i - 6) * 0.14 + (0.035 if row % 2 else -0.035)
            z = 0.045 - row * 0.092
            k.block((x, 1.262 - (z + 0.08) * 0.25 + 0.03, z), (0.132, 0.026, 0.12), k.red, 0.01, pitch=0.31)
    for i, x in enumerate((-0.54, -0.18, 0.18, 0.54)):
        k.rod((x, 0.1, 0.06), (x, 1.05, -0.04), 0.022, k.plank, 7)
        k.blob((x, 1.06, -0.04), (0.028, 0.028, 0.028), k.timber, 2, 0)
        if i == 0:
            k.block((x, 0.15, 0.07), (0.17, 0.24, 0.02), k.silver, 0.035, pitch=-0.12)
        elif i == 1:
            k.block((x, 0.27, 0.05), (0.18, 0.035, 0.03), k.iron, 0.008)
            for d in (-0.075, 0, 0.075):
                k.rod((x + d, 0.27, 0.05), (x + d, 0.04, 0.08), 0.012, k.iron, 6, 0.004)
        elif i == 2:
            k.block((x, 0.11, 0.07), (0.3, 0.035, 0.04), k.iron, 0.008)
            for n in range(7):
                k.rod((x - 0.135 + n * 0.045, 0.11, 0.08), (x - 0.135 + n * 0.045, 0.02, 0.12), 0.009, k.iron, 5)
        else:
            k.block((x + 0.06, 0.1, 0.08), (0.18, 0.11, 0.02), k.iron, 0.01, pitch=-0.5)
    k.lathe((0.0, 0, 0.14), [(0, 0.09), (0.18, 0.12)], k.clay, 10)


def milk_churns(k):
    k.block((0, 0.03, 0), (0.82, 0.06, 0.56), k.plank, 0.012)
    profile = ((0, 0.16), (0.03, 0.17), (0.42, 0.17), (0.52, 0.09), (0.66, 0.085), (0.67, 0.11),
               (0.72, 0.1), (0.75, 0.02))
    for x, z, s in ((-0.2, -0.04, 1.0), (0.18, -0.08, 0.92), (0.06, 0.18, 0.7)):
        k.lathe((x, 0.06, z), [(h * s, r * s) for h, r in profile], k.silver, 16)
        for y in (0.1, 0.4):
            k.lathe((x, 0.06 + y * s, z), [(0, 0.178 * s), (0.025, 0.178 * s)], k.iron, 16)
        k.path([(x - 0.1 * s, 0.06 + 0.56 * s, z), (x - 0.18 * s, 0.06 + 0.5 * s, z),
                (x - 0.16 * s, 0.06 + 0.4 * s, z)], [0.012] * 3, k.iron, 5)


def firewood_stack(k):
    """2 by 1."""
    for x in (-0.82, 0.82):
        k.block((x, 0.48, 0), (0.08, 0.96, 0.36), k.timber, 0.016)
    k.block((0, 0.03, 0), (1.68, 0.06, 0.34), k.timber, 0.012)
    for row in range(5):
        for i in range(9 - row % 2):
            x, y = -0.68 + i * 0.17 + (row % 2) * 0.085, 0.14 + row * 0.147
            r = k.rng.uniform(0.072, 0.088)
            z = k.rng.uniform(-0.015, 0.015)
            cleft = (k.rng.uniform(-0.3, 0.3), math.pi * 1.25) if (i + row * 3) % 5 == 2 else None
            k.log((x, y, z - 0.2), (x, y, z + 0.2), r, split=cleft, sides=10)
    k.block((0, 1.03, 0), (1.86, 0.06, 0.52), k.tile, 0.018, pitch=0.18)
    k.block((0.98, 0.16, 0.1), (0.24, 0.32, 0.24), k.timber, 0.07)
    k.rod((0.98, 0.32, 0.1), (1.08, 0.66, 0.16), 0.022, k.plank, 6)
    k.block((0.985, 0.35, 0.1), (0.14, 0.09, 0.025), k.silver, 0.008, roll=0.3)


def pumpkin(k, at, size):
    x, y, z = at
    colour = k.rng.choice(("E07B25", "D4691E", "EC9433"))
    skin = paint("Pumpkin " + colour, colour, 0.55)
    for i in range(9):
        a = math.tau * i / 9
        k.blob((x + math.cos(a) * size * 0.42, y + size * 0.72, z + math.sin(a) * size * 0.42),
               (size * 0.52, size * 0.72, size * 0.52), skin, 2, 0.02)
    k.path([(x, y + size * 1.35, z), (x + 0.02, y + size * 1.62, z), (x + 0.07, y + size * 1.7, z)],
           [size * 0.13, size * 0.1, size * 0.07], k.leaf[0], 7)


def pumpkin_patch(k):
    """2 by 2."""
    k.blob((0, 0.0, 0), (0.86, 0.07, 0.76), soil(), 3, 0.1)
    for x, z, s in ((-0.42, -0.26, 0.24), (0.3, 0.12, 0.3), (-0.22, 0.38, 0.16), (0.48, -0.38, 0.15),
                    (-0.5, 0.18, 0.12)):
        pumpkin(k, (x, 0.02, z), s)
    k.path([(-0.7, 0.07, -0.1), (-0.2, 0.09, 0.05), (0.1, 0.07, -0.34), (0.65, 0.08, -0.2), (0.7, 0.07, 0.4)],
           [0.022] * 5, k.leaf, 6)
    for _ in range(130):
        at = (k.rng.uniform(-0.82, 0.82), k.rng.uniform(0.07, 0.17), k.rng.uniform(-0.72, 0.72))
        leaf(k, at, k.rng.uniform(0.1, 0.17), k.leaf)


def windmill(k):
    """2 by 2: a timber water-pumper with a tail vane."""
    for x in (-1, 1):
        for z in (-1, 1):
            k.block((x * 0.6, 0.06, z * 0.6), (0.24, 0.12, 0.24), k.stone, 0.03)
            k.rod((x * 0.6, 0.08, z * 0.6), (x * 0.16, 2.6, z * 0.16), 0.05, k.timber, 7)
    for y, half in ((0.75, 0.48), (1.55, 0.34), (2.25, 0.21)):
        corners = [(-half, y, -half), (half, y, -half), (half, y, half), (-half, y, half)]
        for i in range(4):
            k.rod(corners[i], corners[(i + 1) % 4], 0.026, k.timber, 6)
    k.block((0, 2.64, 0), (0.44, 0.07, 0.44), k.plank, 0.016)
    k.rod((0, 2.66, 0), (0, 2.9, 0), 0.05, k.iron, 8)
    k.rod((0, 2.9, -0.2), (0, 2.9, 0.3), 0.045, k.iron, 9)
    vane = [paint("Silver vane", "C9D0CF", 0.45), paint("Silver vane red", "B04A36", 0.45)]
    with part(k, "Motion spin", (0, 2.9, 0.27)):
        for i in range(14):
            a = math.tau * i / 14
            k.c.face([P(math.cos(a + d) * r, 2.9 + math.sin(a + d) * r, z)
                      for d, r, z in ((-0.11, 0.24, 0.24), (0.11, 0.24, 0.3), (0.17, 0.72, 0.31), (-0.17, 0.72, 0.21))],
                     vane[1 if i % 7 == 0 else 0])
        for r in (0.3, 0.66):
            circle(k, (0, 2.9, 0.27), r, 0.011, k.iron, 20, upright=False)
        k.blob((0, 2.9, 0.3), (0.08, 0.08, 0.06), k.brass, 2, 0)
    k.rod((0, 2.9, -0.2), (0, 2.9, -0.66), 0.018, k.iron, 6)
    k.block((0, 2.9, -0.82), (0.025, 0.34, 0.42), vane[1], 0.008)
    with part(k, "Motion bob", (0, 1.5, 0)):
        k.rod((0, 2.62, 0), (0, 0.72, 0), 0.016, k.iron, 6)
        k.rod((0, 1.55, 0), (0, 1.75, 0), 0.03, k.brass, 8)
    k.rod((0, 0.78, 0), (0, 0.3, 0), 0.035, k.iron, 8)
    k.path([(0, 0.66, 0), (0, 0.7, 0.14), (0, 0.63, 0.2)], [0.026] * 3, k.iron, 8)
    k.lathe((0, 0, 0), [(0, 0.32), (0.3, 0.35), (0.34, 0.37), (0.4, 0.37), (0.4, 0.32), (0.32, 0.31)], k.stone, 14)
    pool(k, (0, 0.37, 0), 0.315)
    stream(k, (0, 0.63, 0.2), (0, 0.55, 0.23), (0, 0.375, 0.24), 0.024)
    splash(k, (0, 0.375, 0.24), 0.13)


def farm_cart(k):
    """2 by 1: a plank cart of produce on two tall wheels."""
    for z in (-0.4, 0.4):
        circle(k, (-0.18, 0.34, z), 0.31, 0.04, k.iron, 18, upright=False)
        for i in range(8):
            a = math.tau * i / 8
            k.rod((-0.18, 0.34, z), (-0.18 + math.cos(a) * 0.3, 0.34 + math.sin(a) * 0.3, z), 0.022, k.timber[0], 5)
        k.rod((-0.18, 0.34, z - 0.06), (-0.18, 0.34, z + 0.06), 0.062, k.brass, 8)
    k.rod((-0.18, 0.34, -0.4), (-0.18, 0.34, 0.4), 0.025, k.iron, 8)
    for i in range(5):
        k.block((-0.14, 0.47, -0.26 + i * 0.13), (1.1, 0.045, 0.12), k.plank, 0.01)
    for y in (0.57, 0.7):
        for z in (-0.34, 0.34):
            k.block((-0.14, y, z), (1.14, 0.09, 0.035), k.plank, 0.01)
        for x in (-0.7, 0.42):
            k.block((x, y, 0), (0.035, 0.09, 0.66), k.plank, 0.01)
    for x in (-0.7, -0.14, 0.42):
        for z in (-0.355, 0.355):
            k.block((x, 0.62, z), (0.05, 0.3, 0.03), k.timber, 0.006)
    for z in (-0.27, 0.27):
        k.rod((0.4, 0.46, z), (0.92, 0.36, z), 0.028, k.timber, 7)
        k.rod((0.74, 0.39, z), (0.74, 0.02, z), 0.028, k.timber, 7)
    for _ in range(9):
        at = (k.rng.uniform(-0.56, 0.22), 0.46, k.rng.uniform(-0.2, 0.2))
        pumpkin(k, at, k.rng.uniform(0.08, 0.12))
    for x, z in ((0.3, 0.14), (-0.6, -0.14), (0.28, -0.18)):
        bush(k, (x, 0.66, z), (0.11, 0.09, 0.11), 50, k.leaf)


def water_trough(k):
    """2 by 1."""
    for x in (-0.66, 0.66):
        k.block((x, 0.1, 0), (0.14, 0.2, 0.56), k.stone, 0.03)
    k.block((0, 0.23, 0), (1.62, 0.07, 0.46), k.plank, 0.016)
    for z in (-0.23, 0.23):
        for y in (0.33, 0.45):
            k.block((0, y, z), (1.62, 0.11, 0.055), k.plank, 0.012)
    for x in (-0.81, 0.81):
        k.block((x, 0.39, 0), (0.06, 0.25, 0.5), k.timber, 0.012)
    for x in (-0.6, 0, 0.6):
        for z in (-0.262, 0.262):
            k.block((x, 0.39, z), (0.035, 0.26, 0.012), k.iron, 0.003)
    channel(k, (0, 0.455, 0), 0.78, 0.205)
    k.rod((-0.94, 0, 0), (-0.94, 0.9, 0), 0.04, k.iron, 9)
    k.path([(-0.94, 0.82, 0), (-0.76, 0.86, 0), (-0.7, 0.72, 0)], [0.03] * 3, k.iron, 8)
    k.path([(-0.94, 0.9, 0), (-1.04, 1.0, 0), (-0.86, 1.04, 0)], [0.018] * 3, k.brass, 6)
    stream(k, (-0.7, 0.72, 0), (-0.665, 0.66, 0), (-0.63, 0.458, 0), 0.027)
    splash(k, (-0.63, 0.459, 0), 0.19)


def birdhouse(k):
    k.rod((0, 0, 0), (0, 1.35, 0), 0.04, k.timber, 8)
    k.block((0, 1.38, 0), (0.34, 0.035, 0.32), k.plank, 0.008)
    k.block((0, 1.54, 0), (0.28, 0.28, 0.24), paint("Painted sky", "6FA3B8"), 0.012)
    k.gable_roof(0, 1.66, 1.88, 0.2, -0.17, 0.17, k.red, 3, 0.13)
    k.rod((0, 1.57, 0.115), (0, 1.57, 0.128), 0.048, k.iron, 14)
    k.rod((0, 1.49, 0.12), (0, 1.49, 0.2), 0.012, k.timber, 6)
    for i in range(30):
        t = i / 30
        a = t * math.tau * 3
        leaf(k, (math.cos(a) * 0.06, 0.05 + t * 1.2, math.sin(a) * 0.06), 0.08, k.ivy)
    tuft(k, 0.14, 0.08, 0.24, 5, k.bloom)


# New in the garden.

def stone_fountain(k):
    """2 by 2: two basins spilling into each other under a crown of jets."""
    k.lathe((0, 0, 0), [(0, 0.9), (0.1, 0.88), (0.12, 0.8), (0.34, 0.84), (0.42, 0.87), (0.49, 0.87),
                        (0.5, 0.78), (0.42, 0.74)], k.stone[1], 24)
    pool(k, (0, 0.46, 0), 0.76)
    k.lathe((0, 0.4, 0), [(0, 0.2), (0.1, 0.11), (0.5, 0.09), (0.57, 0.16), (0.67, 0.42), (0.73, 0.45),
                          (0.77, 0.45), (0.77, 0.4), (0.72, 0.38)], k.stone[0], 18)
    pool(k, (0, 1.152, 0), 0.4)
    k.lathe((0, 1.1, 0), [(0, 0.09), (0.3, 0.055), (0.36, 0.2), (0.41, 0.21), (0.44, 0.19)], k.stone[1], 14)
    pool(k, (0, 1.543, 0), 0.19, sides=14)
    k.blob((0, 1.6, 0), (0.06, 0.09, 0.06), k.stone[3], 2, 0.05)
    k.blob((0, 1.71, 0), (0.035, 0.035, 0.035), k.brass, 1, 0)

    def ring(n, turn):
        return ((math.cos(a), math.sin(a)) for a in (math.tau * i / n + turn for i in range(n)))

    for x, z in ring(6, 0.0):
        stream(k, (0, 1.72, 0), (x * 0.09, 1.87, z * 0.09), (x * 0.17, 1.55, z * 0.17), 0.012, 5)
    for x, z in ring(8, 0.2):
        stream(k, (x * 0.2, 1.54, z * 0.2), (x * 0.29, 1.52, z * 0.29), (x * 0.32, 1.16, z * 0.32), 0.018, 5)
        splash(k, (x * 0.32, 1.157, z * 0.32), 0.1)
    for x, z in ring(10, 0.0):
        stream(k, (x * 0.44, 1.17, z * 0.44), (x * 0.56, 1.11, z * 0.56), (x * 0.61, 0.47, z * 0.61), 0.025)
        splash(k, (x * 0.61, 0.466, z * 0.61), 0.17)
    for i in range(6):
        a = math.tau * i / 6 + 0.3
        tuft(k, math.cos(a) * 0.9, math.sin(a) * 0.9, 0.16, 3, k.bloom)


def koi_pond(k):
    """2 by 2: koi circling under clear water among lily pads."""
    k.lathe((0, 0, 0), [(0, 0.78), (0.02, 0.76)], paint("Pond floor", "1C4650", 0.6), 22)
    for i in range(22):
        a = math.tau * i / 22
        r = k.rng.uniform(0.79, 0.85)
        k.blob((math.cos(a) * r, 0.08, math.sin(a) * r),
               (k.rng.uniform(0.11, 0.16), k.rng.uniform(0.08, 0.14), k.rng.uniform(0.11, 0.16)),
               k.stone, 2, 0.22)
    orange, white = paint("Koi orange", "EF7A2A", 0.4), paint("Koi white", "F4EBDD", 0.4)
    for name, out, phase, body, mark in (("Motion orbit", 0.42, 0.4, orange, white),
                                         ("Motion orbit", 0.44, 3.5, white, orange),
                                         ("Motion orbit back", 0.22, 1.9, orange, white),
                                         ("Motion orbit back", 0.6, 5.0, orange, white)):
        with part(k, name, (0, 0, 0)):
            # The head leads the way the fish swims round.
            way = 1 if name.endswith("back") else -1
            x, z = math.cos(phase) * out, math.sin(phase) * out
            dx, dz = -math.sin(phase) * way, math.cos(phase) * way
            k.path([(x - dx * 0.16, 0.05, z - dz * 0.16), (x, 0.052, z), (x + dx * 0.15, 0.05, z + dz * 0.15)],
                   [0.018, 0.068, 0.034], body, 8)
            k.blob((x + dx * 0.03, 0.106, z + dz * 0.03), (0.042, 0.016, 0.042), mark, 1, 0)
            for side in (-1, 1):
                k.rod((x - dx * 0.15, 0.05, z - dz * 0.15),
                      (x - dx * 0.28 - dz * side * 0.08, 0.05, z - dz * 0.28 + dx * side * 0.08), 0.02, body, 4, 0.004)
    pool(k, (0, 0.115, 0), 0.78, "deep", 26)
    splash(k, (-0.2, 0.118, -0.22), 0.17)
    splash(k, (0.3, 0.118, 0.3), 0.13)
    pad = paint("Sprig lilypad", "4E8A3C")
    lotus = paint("Lotus", "F2A7B8", 0.6)
    for x, z, r, bloom in ((0.48, -0.08, 0.15, True), (-0.5, 0.24, 0.12, False),
                           (-0.38, -0.44, 0.1, True), (0.28, 0.54, 0.09, False)):
        with part(k, "Motion bob", (x, 0.1, z)):
            k.lathe((x, 0.12, z), [(0, r), (0.012, r * 0.94)], pad, 11)
            if bloom:
                for i in range(7):
                    a = math.tau * i / 7
                    k.blob((x + math.cos(a) * 0.04, 0.157, z + math.sin(a) * 0.04), (0.028, 0.018, 0.028),
                           lotus, 1, 0.1)
                k.blob((x, 0.172, z), (0.022, 0.022, 0.022), k.brass, 1, 0)
    for _ in range(14):
        x, z = -0.62 + k.rng.uniform(-0.1, 0.1), 0.5 + k.rng.uniform(-0.1, 0.1)
        k.rod((x, 0.05, z), (x + k.rng.uniform(-0.08, 0.08), k.rng.uniform(0.35, 0.65), z), 0.01, k.leaf, 4, 0.002)


def flower_bed(k):
    """2 by 1: a raised stone bed."""
    for row in range(2):
        y = 0.07 + row * 0.12
        for i in range(8):
            for z in (-0.31, 0.31):
                k.block((-0.727 + i * 0.2075, y, z), (0.195, 0.11, 0.13), k.stone, 0.03)
        for x in (-0.83, 0.83):
            k.block((x, y, 0), (0.13, 0.11, 0.5), k.stone, 0.03)
    k.blob((0, 0.2, 0), (0.76, 0.05, 0.26), soil(), 2, 0.1)
    for i in range(36):
        x = -0.72 + (i % 12) * 0.13 + k.rng.uniform(-0.03, 0.03)
        row = i // 12
        tuft(k, x, -0.16 + row * 0.16, 0.34 - row * 0.08, 2, k.bloom, 0.042, 0.05, 0.22)


def lavender_row(k):
    """2 by 1."""
    purple = [paint("Lavender", c, 0.9) for c in ("8D6BB5", "7A58A3", "A283C8")]
    sage = [paint("Sprig sage", c) for c in ("7F9A6A", "93AD7C")]
    for x in (-0.6, -0.2, 0.2, 0.6):
        bush(k, (x, 0.16, 0), (0.22, 0.16, 0.24), 90, sage)
        for _ in range(38):
            a, r = k.rng.uniform(0, math.tau), k.rng.uniform(0.02, 0.24)
            tip = (x + math.cos(a) * r, k.rng.uniform(0.42, 0.62), math.sin(a) * r)
            k.rod((x + math.cos(a) * r * 0.4, 0.2, math.sin(a) * r * 0.4), tip, 0.005, sage, 3)
            k.blob(tip, (0.022, 0.065, 0.022), purple, 1, 0.3)


def rose_obelisk(k):
    k.lathe((0, 0, 0), [(0, 0.24), (0.24, 0.3), (0.3, 0.31), (0.31, 0.26)], k.teal[0], 4, math.pi / 4)
    k.lathe((0, 0.29, 0), [(0, 0.24), (0.025, 0.03)], soil(), 4, math.pi / 4)
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for x, z in corners:
        k.rod((x * 0.18, 0.28, z * 0.18), (0, 1.75, 0), 0.022, k.cream, 6)
    for y, half in ((0.62, 0.138), (1.02, 0.09), (1.4, 0.043)):
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            k.rod((a[0] * half, y, a[1] * half), (b[0] * half, y, b[1] * half), 0.014, k.cream, 5)
    k.blob((0, 1.8, 0), (0.05, 0.06, 0.05), k.brass, 2, 0)
    rose = [paint("Rose", c, 0.7) for c in ("C93A50", "E0607A", "B02A44")]
    for i in range(170):
        t = i / 170
        a, r = t * math.tau * 3.5 + k.rng.uniform(-0.5, 0.5), 0.22 * (1 - t) + 0.06
        at = (math.cos(a) * r, 0.34 + t * 1.3 + k.rng.uniform(-0.05, 0.05), math.sin(a) * r)
        leaf(k, at, 0.085, k.ivy)
        if i % 5 == 0:
            k.blob((at[0] * 1.15, at[1] + 0.02, at[2] * 1.15), (0.048, 0.042, 0.048), rose, 2, 0.28)


def tulip_tub(k):
    k.barrel(0, 0, 0.82)
    k.lathe((0, 0.4, 0), [(0, 0.18), (0.035, 0.17)], soil(), 12)
    tulip = [paint("Tulip " + c, c, 0.6) for c in ("E4483C", "F2B030", "E86A9A", "F4E9D4")]
    for i in range(24):
        a, r = k.rng.uniform(0, math.tau), k.rng.uniform(0, 0.17)
        x, z, h = math.cos(a) * r, math.sin(a) * r, k.rng.uniform(0.62, 0.8)
        k.rod((x * 0.6, 0.42, z * 0.6), (x, h, z), 0.008, k.leaf, 4)
        k.lathe((x, h, z), [(0, 0.016), (0.03, 0.038), (0.075, 0.03), (0.085, 0.012)], tulip[i % 4], 7)
        leaf(k, (x, 0.46, z), 0.15, k.leaf)


def toadstools(k):
    k.blob((0, 0.0, 0), (0.42, 0.07, 0.36), k.ivy[1], 3, 0.25)
    cap, stem, dot = paint("Cap red", "C23B2E", 0.45), paint("Stem", "F0E4CB"), paint("Cap dots", "FAF3E2", 0.7)
    for x, z, s in ((-0.14, -0.06, 1.0), (0.2, 0.08, 0.68), (-0.02, 0.22, 0.45), (0.14, -0.2, 0.34)):
        k.lathe((x, 0.02, z), [(0, 0.085 * s), (0.14 * s, 0.055 * s), (0.34 * s, 0.05 * s)], stem, 10)
        k.lathe((x, 0.02 + 0.3 * s, z),
                [(0, 0.21 * s), (0.05 * s, 0.2 * s), (0.13 * s, 0.14 * s), (0.18 * s, 0.03 * s)], cap, 16)
        for _ in range(9):
            a, out = k.rng.uniform(0, math.tau), k.rng.uniform(0.05, 0.17) * s
            y = 0.02 + 0.35 * s + max(0.0, 0.2 * s - out) * 0.66
            k.blob((x + math.cos(a) * out, y, z + math.sin(a) * out), (0.022 * s, 0.01 * s, 0.022 * s), dot, 1, 0.1)
    for _ in range(24):
        a, r = k.rng.uniform(0, math.tau), k.rng.uniform(0.15, 0.4)
        leaf(k, (math.cos(a) * r, 0.05, math.sin(a) * r), 0.09, k.leaf)


def gazebo(k):
    """2 by 2: six posts, a shingled cap and a bench."""
    k.lathe((0, 0, 0), [(0, 0.98), (0.14, 0.95)], k.stone[0], 6)
    k.lathe((0, 0.14, 0), [(0, 0.9), (0.03, 0.89)], k.plank[0], 6)
    corners = [(math.cos(math.tau * i / 6) * 0.82, math.sin(math.tau * i / 6) * 0.82) for i in range(6)]
    for i, (x, z) in enumerate(corners):
        k.block((x, 1.02, z), (0.09, 1.72, 0.09), k.cream, 0.018)
        nx, nz = corners[(i + 1) % 6]
        k.rod((x, 1.82, z), (nx, 1.82, nz), 0.035, k.cream, 6)
        k.path([(x, 1.6, z), ((x + nx) / 2 * 0.97, 1.8, (z + nz) / 2 * 0.97), (nx, 1.6, nz)],
               [0.018] * 3, k.cream, 5)
        if i != 1:  # the way in faces the front
            k.rod((x, 0.52, z), (nx, 0.52, nz), 0.028, k.cream, 6)
            for t in (0.2, 0.4, 0.6, 0.8):
                px, pz = x + (nx - x) * t, z + (nz - z) * t
                k.rod((px, 0.17, pz), (px, 0.52, pz), 0.016, k.cream, 5)
        if i in (3, 4, 5):
            k.rod((x * 0.8, 0.44, z * 0.8), (nx * 0.8, 0.44, nz * 0.8), 0.07, k.teal, 6)
    for row in range(6):
        r, y = 1.14 - row * 0.18, 1.86 + row * 0.13
        k.lathe((0, y, 0), [(0, r), (0.05, r - 0.01), (0.16, max(0.03, r - 0.2))], k.tile[row % 4], 6)
    k.rod((0, 2.64, 0), (0, 2.92, 0), 0.02, k.iron, 6)
    k.blob((0, 2.94, 0), (0.06, 0.07, 0.06), k.brass, 2, 0)
    lantern(k, (0, 1.6, 0), 1.3)
    k.rod((0, 1.75, 0), (0, 2.0, 0), 0.006, k.iron, 4)
    for x, z in (corners[0], corners[3]):
        vine(k, [(x * 1.06, 0.16, z * 1.06), (x * 1.1, 1.0, z * 1.1), (x * 1.04, 1.9, z * 1.04)], 36, 8)


PIECES = (fire_pit, lamp_post, picnic_table, parasol_table, wheelbarrow, scarecrow, birdbath, sundial,
          garden_well, hammock, swing_bench, mailbox, topiary, planter_box, log_bench, cold_frame,
          hay_bales, beehive, compost_bin, rain_barrel, tool_rack, milk_churns, firewood_stack,
          pumpkin_patch, windmill, farm_cart, water_trough, birdhouse,
          stone_fountain, koi_pond, flower_bed, lavender_row, rose_obelisk, tulip_tub, toadstools, gazebo)
