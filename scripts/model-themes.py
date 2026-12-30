"""Fences, walls and gates in several styles, and the themed decorations.

Run by `model-fixtures.py`, which lends the helpers. A fence or wall is half a run, from a
hex's middle out to +X, plus a `_span` for the longer run to a neighbour two hexes off.
A gate's two posts stand 0.8 either side of its middle.
"""
SPAN = 0.46 * math.sqrt(3)
def tones(name, *colors):
    return [material(f"{name} {i}", color) for i, color in enumerate(colors)]


def dress():
    """The pieces' own paints, made afresh: each build starts from an empty file."""
    winter()
    global paper, flame, grin, brick, bamboo, thatch, rope, moss, lacquer, sand, pumpkin, canvas
    paper = glow("Lit paper", "FFCB7A", 0.7)
    flame = glow("Lit flame", "FF9A2E", 1.8)
    grin = glow("Lit grin", "FFB43C", 1.5)
    brick = tones("Brick", "A8472F", "B85A3A", "93402F")
    bamboo = tones("Bamboo", "C9A452", "B8913F", "D6B466")
    thatch = tones("Thatch", "C9A04A", "B98C38", "D9B45C")
    rope = material("Rope", "C8A97A")
    moss = tones("Ivy moss", "5F7A36", "718C3E")
    lacquer = material("Vermilion", "C2432B", 0.5)
    sand = material("Raked sand", "D9CCA6")
    pumpkin = tones("Pumpkin", "D9781F", "E58A26", "C4661A")
    canvas = tones("Canvas", "2F7F86", "EDE0C0", "D1603D")


def winter():
    """Paints for the holiday set."""
    global snow, fir, gold, cane_red, coal, parol
    parol = [glow(f"Parol {i}", colour, 1.1) for i, colour in enumerate(("FF5A4A", "FFD15C", "5FD17A"))]
    snow = tones("Snow", "EEF4F8", "E2ECF4", "F8FBFC")
    fir = tones("Fir", "2F5D45", "3A6E4E", "28503D")
    gold = material("Gilt", "E5B23E", 0.35)
    cane_red = material("Candy red", "C4342D", 0.45)
    coal = material("Coal", "2B2A2C")


def iron_fence_span(k):
    for y in (0.16, 0.74):
        k.block((SPAN / 2, y, 0), (SPAN, 0.035, 0.028), k.iron, 0.007)
    for i in range(1, 7):
        x = SPAN * i / 6 - 0.01
        k.rod((x, 0.05, 0), (x, 0.88, 0), 0.014, k.iron)
        k.lathe((x, 0.88, 0), [(0, 0.016), (0.02, 0.03), (0.05, 0.026), (0.13, 0.002)], k.brass)
        k.path([(x - 0.065 + math.cos(a) * (0.05 - 0.005 * n), 0.45 + math.sin(a) * (0.075 - 0.007 * n), 0)
                for n, a in enumerate(i * 0.8 for i in range(9))], [0.008] * 9, k.iron)


def ranch_fence_span(k):
    for y in (0.24, 0.52, 0.80):
        k.block((SPAN / 2, y, 0.045), (SPAN, 0.11, 0.035), k.linen[round(y * 10) % 3], 0.014)


def courses(k, length, mats, block, rows, deep):
    """A wall face of laid blocks from the middle out to +X."""
    tall = 0.58 / rows
    for row in range(rows):
        x = -block / 2 if row % 2 else 0.0
        while x < length - 0.02:
            lo, hi = max(x, 0.0), min(x + block, length)
            x += block
            if hi - lo > 0.04:
                k.block(((lo + hi) / 2, tall * (row + 0.5), 0),
                        (hi - lo - 0.012, tall - 0.012, deep * k.rng.uniform(0.92, 1.05)), mats, 0.022)


def stone_wall_run(k, length):
    courses(k, length, k.stone, 0.24, 3, 0.26)
    for i in range(round(length / 0.23)):
        x = 0.115 + i * 0.23
        k.block((min(x, length - 0.11), 0.62, 0), (0.22, 0.08, 0.34), k.stone, 0.03)
    for _ in range(int(length * 9)):
        k.blob((k.rng.uniform(0.05, length), k.rng.uniform(0.02, 0.1), k.rng.choice((-0.14, 0.14))),
               (0.05, 0.035, 0.035), moss, 1, 0.3)


def stone_wall(k):
    k.block((0, 0.35, 0), (0.3, 0.7, 0.3), k.stone, 0.05)
    k.blob((0, 0.74, 0), (0.17, 0.09, 0.17), k.stone, 2, 0.08)
    stone_wall_run(k, 0.46)


def stone_wall_span(k):
    stone_wall_run(k, SPAN)


def brick_wall_run(k, length):
    k.block((length / 2, 0.29, 0), (length, 0.57, 0.14), k.stone[0], 0.01)
    courses(k, length, brick, 0.2, 6, 0.2)
    k.block((length / 2, 0.615, 0), (length, 0.07, 0.28), k.stone[3], 0.022)


def brick_wall(k):
    k.block((0, 0.36, 0), (0.22, 0.71, 0.22), k.stone[0], 0.01)
    for row in range(8):
        y = 0.045 + row * 0.088
        for side in (-1, 1):
            # Laid round the corners, each course turned from the last.
            long, across = ((0.0, side * 0.098), (0.27, 0.078, 0.075)), ((side * 0.098, 0.0), (0.075, 0.078, 0.12))
            for (x, z), (w, h, d) in (long, across):
                k.block((x, y, z) if row % 2 else (z, y, x), (w, h, d) if row % 2 else (d, h, w), brick, 0.012)
    k.block((0, 0.75, 0), (0.33, 0.07, 0.33), k.stone[3], 0.022)
    k.blob((0, 0.84, 0), (0.08, 0.08, 0.08), k.stone, 2, 0)
    brick_wall_run(k, 0.46)


def brick_wall_span(k):
    brick_wall_run(k, SPAN)


def cane(k, x, z, height, radius=0.035):
    k.rod((x, 0, z), (x, height, z), radius, bamboo[k.rng.randrange(3)], 7)
    for y in (height * 0.33, height * 0.68, height - 0.01):
        k.lathe((x, y, z), [(0, radius * 1.18), (0.02, radius * 1.18)], bamboo[1], 7)


def bamboo_run(k, length):
    count = round(length / 0.077)
    for i in range(1, count + 1):
        cane(k, length * i / count, 0, 0.78 + k.rng.uniform(-0.015, 0.015))
    for y in (0.2, 0.62):
        for z in (-0.045, 0.045):
            k.rod((0, y, z), (length, y, z), 0.024, bamboo[2], 7)
        for i in range(2):
            x = length * (i + 0.5) / 2
            k.block((x, y, 0), (0.03, 0.065, 0.13), k.timber[1], 0.006)


def bamboo_fence(k):
    cane(k, 0, 0, 0.94, 0.07)
    bamboo_run(k, 0.46)


def bamboo_fence_span(k):
    bamboo_run(k, SPAN)


def rope_run(k, length):
    for y in (0.62, 0.36):
        points = [(length * i / 8, y - 0.09 * math.sin(math.pi * i / 8), 0) for i in range(9)]
        k.path(points, [0.028] * 9, rope, 6)


def rope_fence(k):
    k.lathe((0, 0, 0), [(0, 0.11), (0.08, 0.09), (0.7, 0.08)], k.timber, 9)
    k.lathe((0, 0.7, 0), [(0, 0.095), (0.05, 0.07), (0.07, 0.02)], k.timber[0], 9)
    for y in (0.62, 0.36):
        k.lathe((0, y - 0.035, 0), [(0, 0.105), (0.07, 0.105)], rope, 9)
    rope_run(k, 0.92 / 2)


def rope_fence_span(k):
    rope_run(k, SPAN)


def picket_gate(k):
    for side in (-1, 1):
        x = side * 0.8
        k.block((x, 0.72, 0), (0.17, 1.44, 0.17), k.cream, 0.03)
        k.blob((x, 1.53, 0), (0.1, 0.1, 0.1), k.cream, 2, 0)
        # The leaf stands swung open behind its post.
        swing = 1.2
        step = Vector((-side * math.cos(swing), 0, -math.sin(swing)))
        yaw = math.atan2(-step.z, step.x)
        for y in (0.28, 0.66):
            k.block((x + step.x * 0.36, y, step.z * 0.36), (0.58, 0.08, 0.045), k.plank, 0.012, yaw=yaw)
        for i in range(5):
            d = 0.12 + i * 0.12
            tall = 0.82 + 0.14 * math.sin(math.pi * (i + 0.5) / 5)
            k.block((x + step.x * d, tall / 2, step.z * d), (0.085, tall, 0.05), k.cream, 0.01, yaw=yaw)
    arc(k, 0, 1.4, 0.8, 0.09, 0.14, k.cream, 15)
    vine(k, [(-0.86, 0.1, 0.11), (-0.84, 1.0, 0.12), (-0.62, 1.95, 0.12), (0.0, 2.24, 0.12),
             (0.55, 2.02, 0.12)], 26, 5)


def brick_gate(k):
    for side in (-1, 1):
        x = side * 0.8
        for row in range(10):
            y = 0.075 + row * 0.15
            k.block((x, y, 0), (0.34, 0.138, 0.34), brick, 0.022, yaw=0.04 * (-1) ** row)
        k.block((x, 1.55, 0), (0.44, 0.08, 0.44), k.stone[3], 0.025)
        lantern(k, (x, 1.73, 0), 1.0)
    arc(k, 0, 1.56, 0.76, 0.22, 0.26, brick, 15, 0.12, math.pi - 0.12)
    k.block((0, 2.33, 0), (0.18, 0.3, 0.32), k.stone[3], 0.035)


def torii_gate(k):
    for side in (-1, 1):
        x = side * 0.8
        k.lathe((x, 0, 0), [(0, 0.17), (0.14, 0.14), (0.18, 0.12)], k.stone, 10)
        k.lathe((x, 0.16, 0), [(0, 0.1), (1.86, 0.085)], lacquer, 10)
    k.block((0, 1.7, 0), (1.98, 0.13, 0.12), lacquer, 0.02)
    k.block((0, 1.9, 0), (0.12, 0.3, 0.1), lacquer, 0.02)
    k.block((0, 2.08, 0), (2.14, 0.12, 0.17), lacquer, 0.02)
    k.block((0, 2.19, 0), (1.5, 0.11, 0.22), k.iron, 0.02)
    for side in (-1, 1):
        k.block((side * 0.95, 2.23, 0), (0.55, 0.11, 0.22), k.iron, 0.02, roll=side * 0.17)


def tiki_gate(k):
    for side in (-1, 1):
        x = side * 0.8
        for i, (y, r) in enumerate(((0.0, 0.17), (0.5, 0.15), (1.0, 0.17))):
            k.lathe((x, y, 0), [(0, r), (0.48, r * 0.86)], k.timber[i % 3], 8)
            for eye in (-0.06, 0.06):
                k.blob((x + eye, y + 0.32, r * 0.86), (0.035, 0.025, 0.03), k.cream, 1, 0)
            k.block((x, y + 0.15, r * 0.88), (0.15, 0.06, 0.04), k.red[0], 0.01)
        k.lathe((x, 1.5, 0), [(0, 0.16), (0.08, 0.2), (0.11, 0.1)], k.timber[0], 8)
        k.blob((x, 1.73, 0), (0.07, 0.12, 0.07), flame, 1, 0.1)
    for y, z in ((1.68, -0.05), (1.82, 0.05)):
        k.rod((-0.86, y, z), (0.86, y, z), 0.045, bamboo[0], 8)
    for i in range(70):
        x = k.rng.uniform(-0.6, 0.6)
        k.c.blade(P(x, 1.84, k.rng.uniform(-0.06, 0.1)),
                  P(x + k.rng.uniform(-0.07, 0.07), 1.84 - k.rng.uniform(0.2, 0.42), 0.14),
                  0.035, k.pick(thatch))


def stone_lantern(k):
    k.lathe((0, 0, 0), [(0, 0.27), (0.1, 0.24), (0.16, 0.13)], k.stone, 6)
    k.lathe((0, 0.16, 0), [(0, 0.1), (0.42, 0.085)], k.stone[1], 6)
    k.lathe((0, 0.58, 0), [(0, 0.12), (0.07, 0.24), (0.11, 0.23)], k.stone, 6)
    k.block((0, 0.84, 0), (0.22, 0.24, 0.22), paper, 0.02)
    for dx in (-1, 1):
        for dz in (-1, 1):
            k.block((dx * 0.12, 0.83, dz * 0.12), (0.055, 0.28, 0.055), k.stone[1], 0.012)
    k.lathe((0, 0.95, 0), [(0, 0.36), (0.07, 0.34), (0.22, 0.09)], k.stone, 6)
    k.blob((0, 1.22, 0), (0.07, 0.09, 0.07), k.stone[1], 2, 0)
    for _ in range(12):
        a = k.rng.uniform(0, math.tau)
        k.blob((math.cos(a) * 0.26, 0.04, math.sin(a) * 0.26), (0.06, 0.04, 0.06), moss, 1, 0.3)


def water_basin(k):
    """A low stone basin with a bamboo spout running into it."""
    k.lathe((0.08, 0, 0), [(0, 0.24), (0.1, 0.31), (0.28, 0.3), (0.3, 0.24)], k.stone, 10)
    pool(k, (0.08, 0.303, 0), 0.235)
    cane(k, -0.34, -0.1, 0.66, 0.045)
    k.rod((-0.34, 0.56, -0.1), (-0.02, 0.47, -0.02), 0.028, bamboo[2], 7)
    stream(k, (-0.02, 0.47, -0.02), (0.01, 0.43, -0.01), (0.03, 0.307, 0.0), 0.014)
    splash(k, (0.03, 0.308, 0.0), 0.12)
    k.rod((-0.1, 0.33, 0.16), (0.34, 0.33, 0.06), 0.016, bamboo[0], 6)
    k.blob((0.34, 0.34, 0.06), (0.055, 0.04, 0.055), bamboo[1], 1, 0)
    for x, z, r in ((0.34, 0.26, 0.11), (-0.22, 0.26, 0.08), (0.36, -0.24, 0.09)):
        k.blob((x, r * 0.45, z), (r, r * 0.65, r), k.stone, 1, 0.2)
    bush(k, (-0.3, 0.1, -0.28), (0.14, 0.12, 0.14), 34, k.leaf)


def zen_rocks(k):
    """2 by 2: raked sand round three mossed stones."""
    k.lathe((0, 0, 0), [(0, 0.86), (0.05, 0.84)], sand, 28)
    for i in range(3):
        a = k.rng.uniform(0, math.tau)
        for ring_at in (0.6, 0.7, 0.8):
            points = [(math.cos(t * math.tau / 36) * ring_at, 0.057,
                       math.sin(t * math.tau / 36) * ring_at) for t in range(37)]
            k.path(points, [0.01] * 37, sand, 4)
        break
    for x, z, size in ((-0.18, -0.1, 0.27), (0.24, 0.16, 0.18), (0.14, -0.32, 0.12)):
        k.blob((x, size * 0.7, z), (size * 0.85, size, size * 0.8), k.stone, 2, 0.18)
        for ring_at in (size + 0.07, size + 0.14):
            points = [(x + math.cos(t * math.tau / 24) * ring_at, 0.057,
                       z + math.sin(t * math.tau / 24) * ring_at) for t in range(25)]
            k.path(points, [0.011] * 25, k.cream, 4)
        for _ in range(int(size * 40)):
            a = k.rng.uniform(0, math.tau)
            k.blob((x + math.cos(a) * size * 0.85, 0.07, z + math.sin(a) * size * 0.8),
                   (0.05, 0.035, 0.05), moss, 1, 0.3)


def tiki_torch(k):
    k.lathe((0, 0, 0), [(0, 0.12), (0.08, 0.06)], k.stone, 8)
    cane(k, 0, 0, 1.3, 0.04)
    k.lathe((0, 1.26, 0), [(0, 0.06), (0.2, 0.13), (0.23, 0.1)], bamboo[1], 8)
    for i in range(8):
        a = math.tau * i / 8
        k.rod((math.cos(a) * 0.055, 1.28, math.sin(a) * 0.055),
              (math.cos(a) * 0.135, 1.48, math.sin(a) * 0.135), 0.012, k.timber[1], 5)
    k.lathe((0, 1.46, 0), [(0, 0.085), (0.1, 0.075), (0.27, 0.004)], flame, 7)


def surf_rack(k):
    """2 by 1: boards leaning in a driftwood rack."""
    for x in (-0.7, 0.7):
        k.rod((x, 0, 0.05), (x, 0.8, -0.05), 0.055, k.timber, 7)
    k.rod((-0.82, 0.72, -0.04), (0.82, 0.72, -0.04), 0.045, k.timber[2], 7)
    for i, x in enumerate((-0.44, 0.0, 0.44)):
        mats = canvas[i]
        k.blob((x, 0.76, 0.06), (0.17, 0.78, 0.045), mats, 3, 0)
        k.blob((x, 0.76, 0.105), (0.025, 0.66, 0.012), canvas[(i + 1) % 3], 2, 0)


def beach_lounger(k):
    """2 by 1: a slatted lounger under a striped cushion."""
    for x in (-0.6, 0.55):
        for z in (-0.25, 0.25):
            k.block((x, 0.14, z), (0.07, 0.28, 0.07), k.timber, 0.015)
    k.block((0.1, 0.3, 0), (1.25, 0.06, 0.6), k.plank, 0.02)
    k.block((-0.66, 0.55, 0), (0.68, 0.06, 0.6), k.plank, 0.02, roll=-0.85)
    for i in range(8):
        k.block((-0.4 + i * 0.145, 0.37, 0), (0.135, 0.09, 0.52), canvas[i % 2], 0.03)
    for i in range(4):
        k.block((-0.5 - i * 0.092, 0.47 + i * 0.104, 0), (0.135, 0.09, 0.52), canvas[i % 2], 0.03, roll=-0.85)
    k.rod((0.66, 0.02, 0.44), (0.66, 0.42, 0.44), 0.025, k.timber)
    k.lathe((0.66, 0.42, 0.44), [(0, 0.16), (0.04, 0.16)], k.plank, 10)
    k.lathe((0.66, 0.46, 0.44), [(0, 0.04), (0.11, 0.055)], canvas[2], 8)


def gourd(k, at, size, face=False):
    x, y, z = at
    for i in range(8):
        a = math.tau * i / 8
        k.blob((x + math.cos(a) * size * 0.42, y + size * 0.72, z + math.sin(a) * size * 0.42),
               (size * 0.62, size * 0.72, size * 0.62), pumpkin[i % 3], 2, 0)
    k.path([(x, y + size * 1.35, z), (x + 0.02, y + size * 1.55, z), (x + 0.07, y + size * 1.66, z)],
           [size * 0.14, size * 0.11, size * 0.08], moss[0], 6)
    if face:
        front = z + size * 1.02
        for side in (-1, 1):
            k.lathe((x + side * size * 0.32, y + size * 0.82, front),
                    [(0, size * 0.17), (size * 0.26, 0.003)], grin, 3)
        for i in range(5):
            u = -0.44 + i * 0.22
            k.block((x + u * size, y + size * (0.38 + 0.5 * u * u + 0.07 * (i % 2)), front),
                    (size * 0.2, size * 0.15, size * 0.08), grin, 0.004)


def jack_lanterns(k):
    gourd(k, (-0.14, 0, -0.04), 0.28, True)
    gourd(k, (0.24, 0, 0.12), 0.18, True)
    gourd(k, (0.2, 0, -0.26), 0.13)
    for _ in range(40):
        at = (k.rng.uniform(-0.42, 0.42), 0.015, k.rng.uniform(-0.4, 0.4))
        leaf(k, at, k.rng.uniform(0.07, 0.11), thatch)


def corn_stook(k):
    for i in range(46):
        a, far = k.rng.uniform(0, math.tau), k.rng.uniform(0.18, 0.34)
        foot = (math.cos(a) * far, 0, math.sin(a) * far)
        waist = (foot[0] * 0.25, 0.74, foot[2] * 0.25)
        top = (foot[0] * 0.95, 1.36 + k.rng.uniform(-0.1, 0.14), foot[2] * 0.95)
        k.path([foot, waist, top], [0.018, 0.015, 0.008], thatch[i % 3], 4)
        k.c.blade(P(*waist), P(top[0] * 1.5, top[1] - 0.12, top[2] * 1.5), 0.05, k.pick(thatch))
    for y in (0.72, 0.8):
        k.lathe((0, y, 0), [(0, 0.11), (0.035, 0.11)], k.red[0], 10)
    for x, z, size in ((0.34, 0.24, 0.12), (-0.36, 0.18, 0.09)):
        gourd(k, (x, 0, z), size)


def cider_barrels(k):
    """2 by 1: barrels on their stand, a full crate of apples beside."""
    def barrel(x, y, z):
        k.lathe((x, y, z), [(0, 0.21), (0.14, 0.27), (0.34, 0.27), (0.48, 0.21)], k.plank, 14)
        for at in (0.05, 0.4):
            k.lathe((x, y + at, z), [(0, 0.262), (0.035, 0.262)], k.iron, 14)
        k.lathe((x, y + 0.48, z), [(0, 0.19), (0.012, 0.19)], k.timber, 14)
    barrel(-0.55, 0, -0.04)
    barrel(-0.03, 0, -0.04)
    barrel(-0.29, 0.48, -0.04)
    k.block((0.55, 0.14, 0.06), (0.5, 0.28, 0.42), k.timber, 0.025)
    for y in (0.07, 0.21):
        k.block((0.55, y, 0.28), (0.52, 0.07, 0.025), k.plank, 0.008)
    for i in range(22):
        k.blob((0.55 + k.rng.uniform(-0.18, 0.18), 0.3 + k.rng.uniform(0, 0.07),
                0.06 + k.rng.uniform(-0.14, 0.14)), (0.065, 0.062, 0.065),
               k.red[i % 3] if i % 4 else k.leaf[2], 2, 0)


def drift(k, spread, count=12):
    """A skirt of settled snow."""
    for _ in range(count):
        a, far = k.rng.uniform(0, math.tau), k.rng.uniform(0.3, 1.0) * spread
        size = k.rng.uniform(0.09, 0.16)
        k.blob((math.cos(a) * far, 0.01, math.sin(a) * far), (size, 0.045, size), snow[0], 2, 0.08)


def candy_post(k, x, z, height, radius):
    bands = max(3, round(height / 0.13))
    for i in range(bands):
        k.rod((x, height * i / bands, z), (x, height * (i + 1) / bands, z), radius,
              cane_red if i % 2 else snow[2], 9)


def garland(k, a, b, sag, bulbs=True):
    """Fir swagged between two points, strung with lights."""
    for i in range(13):
        t = i / 12
        at = [a[j] + (b[j] - a[j]) * t for j in range(3)]
        at[1] -= sag * math.sin(math.pi * t)
        bush(k, at, (0.05, 0.05, 0.06), 9, fir)
        if bulbs and i % 3 == 1:
            k.blob((at[0], at[1] - 0.045, at[2] + 0.065), (0.022, 0.028, 0.022),
                   flame if i % 2 else paper, 1, 0)


def holiday_fence_run(k, length):
    for i in range(1, 4):
        x = length * i / 3 - 0.05
        candy_post(k, x, 0, 0.56, 0.028)
        k.blob((x, 0.58, 0), (0.045, 0.03, 0.045), snow[0], 1, 0)
    garland(k, (0, 0.5, 0), (length, 0.5, 0), 0.1)


def holiday_fence(k):
    candy_post(k, 0, 0, 0.82, 0.055)
    k.blob((0, 0.87, 0), (0.085, 0.085, 0.085), gold, 2, 0)
    holiday_fence_run(k, 0.46)


def holiday_fence_span(k):
    holiday_fence_run(k, SPAN)


def wreath_gate(k):
    for side in (-1, 1):
        candy_post(k, side * 0.8, 0, 1.6, 0.09)
        k.blob((side * 0.8, 1.66, 0), (0.12, 0.12, 0.12), gold, 2, 0)
        k.blob((side * 0.8, 0.02, 0), (0.24, 0.1, 0.24), snow[0], 2, 0.1)
    for i in range(27):
        a = math.pi * i / 26
        at = (math.cos(a) * 0.8, 1.66 + math.sin(a) * 0.55, 0)
        bush(k, at, (0.11, 0.11, 0.13), 26, fir)
        if i % 3 == 1:
            k.blob((at[0], at[1], 0.14), (0.028, 0.028, 0.028), flame if i % 2 else paper, 1, 0)
    for i in range(12):
        a = math.tau * i / 12
        bush(k, (math.cos(a) * 0.19, 1.92 + math.sin(a) * 0.19, 0.1), (0.08, 0.08, 0.07), 20, fir)
        if i % 2:
            k.blob((math.cos(a) * 0.2, 1.92 + math.sin(a) * 0.2, 0.18), (0.02, 0.02, 0.02), cane_red, 1, 0)
    for side in (-1, 1):
        k.blob((side * 0.07, 1.7, 0.2), (0.085, 0.05, 0.03), cane_red, 1, 0)
        k.rod((side * 0.02, 1.68, 0.2), (side * 0.11, 1.52, 0.2), 0.022, cane_red, 5)


def holiday_tree(k):
    """2 by 2: a decked fir with its presents."""
    k.rod((0, 0, 0), (0, 0.4, 0), 0.12, k.timber[0], 9)
    tiers = ((0.3, 0.82), (0.72, 0.68), (1.12, 0.54), (1.5, 0.41), (1.86, 0.28))
    for y, r in tiers:
        k.lathe((0, y, 0), [(0, r * 0.86), (0.6 * r + 0.14, 0.03)], fir[2], 14)
        for _ in range(int(r * 280)):
            a, up = k.rng.uniform(0, math.tau), k.rng.random() ** 1.5
            far = r * (1 - up * 0.9)
            leaf(k, (math.cos(a) * far, y + up * (0.6 * r + 0.12), math.sin(a) * far),
                 k.rng.uniform(0.07, 0.11), fir)
        for i in range(int(r * 11)):
            a = math.tau * i / int(r * 11) + y * 3
            k.blob((math.cos(a) * r * 0.9, y + 0.07, math.sin(a) * r * 0.9), (0.047,) * 3,
                   (cane_red, gold, paper)[i % 3], 2, 0)
        for i in range(int(r * 9)):
            a = math.tau * (i + 0.5) / int(r * 9)
            k.blob((math.cos(a) * r * 0.72, y + 0.24 * r + 0.08, math.sin(a) * r * 0.72),
                   (0.1, 0.035, 0.1), snow[0], 1, 0.2)
    for i in range(5):
        a, b = math.pi / 2 + math.tau * i / 5, math.pi / 2 + math.tau * (i + 2) / 5
        k.rod((math.cos(a) * 0.15, 2.3 + math.sin(a) * 0.15, 0),
              (math.cos(b) * 0.15, 2.3 + math.sin(b) * 0.15, 0), 0.022, flame, 5)
    present(k, (0.68, 0, 0.42), 0.26, 0)
    present(k, (-0.56, 0, 0.56), 0.2, 1)
    present(k, (-0.76, 0, 0.1), 0.15, 2)
    drift(k, 0.9, 16)


def present(k, at, size, kind):
    x, y, z = at
    paper_of, ribbon = ((cane_red, gold), (canvas[0], snow[2]), (fir[1], cane_red))[kind % 3]
    k.block((x, y + size / 2, z), (size, size, size), paper_of, 0.015)
    k.block((x, y + size / 2, z), (size * 1.03, size * 1.02, size * 0.18), ribbon, 0.006)
    k.block((x, y + size / 2, z), (size * 0.18, size * 1.02, size * 1.03), ribbon, 0.006)
    for side in (-1, 1):
        k.blob((x + side * size * 0.17, y + size * 1.06, z), (size * 0.2, size * 0.1, size * 0.12),
               ribbon, 1, 0)


def gift_stack(k):
    present(k, (-0.14, 0, 0.0), 0.36, 0)
    present(k, (0.22, 0, 0.14), 0.25, 1)
    present(k, (0.18, 0, -0.22), 0.2, 2)
    present(k, (-0.14, 0.36, 0.0), 0.23, 2)


def snowman(k):
    for y, r in ((0.27, 0.32), (0.7, 0.23), (1.03, 0.165)):
        k.blob((0, y, 0), (r, r * 0.95, r), snow[0], 3, 0.02)
    for side in (-1, 1):
        k.blob((side * 0.058, 1.07, 0.15), (0.022, 0.025, 0.018), coal, 1, 0)
        k.path([(side * 0.19, 0.74, 0), (side * 0.38, 0.86, 0.03), (side * 0.48, 1.04, 0.05)],
               [0.022, 0.018, 0.012], k.timber[0], 5)
    for y in (0.62, 0.74):
        k.blob((0, y, 0.225), (0.026, 0.026, 0.02), coal, 1, 0)
    k.path([(0, 1.02, 0.15), (0, 1.0, 0.24), (0.01, 0.99, 0.32)], [0.035, 0.022, 0.006], pumpkin[1], 7)
    k.lathe((0, 0.87, 0), [(0, 0.155), (0.07, 0.135)], cane_red, 14)
    k.block((0.09, 0.74, 0.17), (0.085, 0.27, 0.04), cane_red, 0.012, roll=0.12)
    k.lathe((0, 1.16, 0), [(0, 0.2), (0.025, 0.2), (0.03, 0.125), (0.21, 0.115), (0.22, 0.02)], coal, 16)
    k.lathe((0, 1.2, 0), [(0, 0.128), (0.045, 0.126)], cane_red, 16)
    drift(k, 0.42, 9)


def sleigh(k):
    """2 by 1: a red sleigh loaded with presents."""
    for z in (-0.28, 0.28):
        runner = [(-0.72, 0.1, z), (-0.3, 0.035, z), (0.4, 0.035, z), (0.7, 0.12, z),
                  (0.8, 0.3, z), (0.7, 0.4, z), (0.62, 0.34, z)]
        k.path(runner, [0.028] * len(runner), gold, 7)
        for x in (-0.4, 0.3):
            k.rod((x, 0.04, z), (x, 0.3, z), 0.022, gold, 6)
        k.block((-0.05, 0.47, z), (0.98, 0.3, 0.05), cane_red, 0.03)
        k.block((-0.05, 0.63, z), (1.02, 0.045, 0.07), gold, 0.012)
    k.block((-0.05, 0.31, 0), (1.0, 0.07, 0.56), k.timber, 0.015)
    k.block((-0.58, 0.66, 0), (0.09, 0.66, 0.6), cane_red, 0.04, roll=0.22)
    k.block((0.48, 0.52, 0), (0.08, 0.38, 0.56), cane_red, 0.04, roll=-0.4)
    present(k, (-0.28, 0.34, -0.04), 0.33, 1)
    present(k, (0.08, 0.34, 0.08), 0.27, 2)
    present(k, (0.3, 0.34, -0.12), 0.19, 0)
    k.blob((-0.3, 0.76, 0.1), (0.15, 0.16, 0.14), k.timber[2], 2, 0.06)


def reindeer(k):
    hide, pale = material("Deer hide", "9A6339"), material("Deer chest", "E4CDA4")
    for x in (-0.24, 0.2):
        for z in (-0.12, 0.12):
            k.path([(x, 0.5, z), (x + 0.02, 0.27, z), (x, 0.03, z)], [0.055, 0.035, 0.03], hide, 7)
            k.lathe((x, 0, z), [(0, 0.042), (0.06, 0.032)], coal, 7)
    k.blob((-0.02, 0.57, 0), (0.36, 0.21, 0.19), hide, 3, 0.03)
    k.path([(0.22, 0.62, 0), (0.34, 0.84, 0), (0.37, 0.96, 0)], [0.11, 0.085, 0.08], hide, 9)
    k.blob((0.42, 1.01, 0), (0.15, 0.11, 0.1), hide, 2, 0)
    k.blob((0.56, 0.98, 0), (0.045, 0.045, 0.045), flame, 2, 0)
    k.blob((0.27, 0.6, 0), (0.14, 0.14, 0.15), pale, 2, 0)
    k.blob((-0.38, 0.65, 0), (0.07, 0.08, 0.06), pale, 1, 0)
    for side in (-1, 1):
        k.blob((0.46, 1.05, side * 0.085), (0.02, 0.022, 0.015), coal, 1, 0)
        k.blob((0.32, 1.1, side * 0.13), (0.035, 0.085, 0.03), hide, 1, 0)
        antler = [(0.37, 1.1, side * 0.05), (0.33, 1.28, side * 0.13), (0.37, 1.44, side * 0.17)]
        k.path(antler, [0.024, 0.018, 0.009], pale, 6)
        for base, tip in ((antler[1], (0.45, 1.36, side * 0.16)), (antler[1], (0.23, 1.38, side * 0.17))):
            k.rod(base, tip, 0.012, pale, 5)
    k.lathe((0.33, 0.8, 0), [(0, 0.11), (0.045, 0.105)], cane_red, 10)
    k.blob((0.43, 0.77, 0), (0.035, 0.04, 0.035), gold, 1, 0)


def cocoa_stand(k):
    """2 by 1: a cocoa counter under a snowy awning."""
    k.block((0, 0.36, 0), (1.3, 0.72, 0.5), k.timber, 0.025)
    for i in range(9):
        k.block((-0.56 + i * 0.14, 0.36, 0.26), (0.13, 0.68, 0.025), cane_red if i % 2 else snow[2], 0.008)
    k.block((0, 0.76, 0.02), (1.44, 0.07, 0.64), k.plank, 0.02)
    for x in (-0.66, 0.66):
        k.block((x, 1.2, -0.2), (0.07, 0.9, 0.07), k.timber[0], 0.012)
    for i in range(8):
        k.block((-0.63 + i * 0.18, 1.69, 0.04), (0.18, 0.055, 0.66), cane_red if i % 2 else snow[2],
                0.012, pitch=0.3)
    for i in range(11):
        k.blob((-0.68 + i * 0.136, 1.8, -0.2), (0.11, 0.065, 0.13), snow[0], 2, 0.08)
    k.lathe((-0.38, 0.79, 0.02), [(0, 0.13), (0.26, 0.13), (0.29, 0.14)], k.brass, 14)
    k.lathe((-0.38, 1.08, 0.02), [(0, 0.13), (0.04, 0.05), (0.07, 0.035)], k.brass, 14)
    for x in (0.02, 0.22, 0.42):
        k.lathe((x, 0.79, 0.14), [(0, 0.05), (0.11, 0.06)], canvas[2], 10)
        k.blob((x, 0.91, 0.14), (0.05, 0.025, 0.05), snow[2], 1, 0.1)
    garland(k, (-0.66, 1.6, 0.34), (0.66, 1.6, 0.34), 0.12)


def candy_lamp(k):
    """A candy cane with a lantern in its crook."""
    candy_post(k, 0, 0, 1.56, 0.06)
    points = [(0.2 - 0.2 * math.cos(a), 1.56 + 0.2 * math.sin(a), 0)
              for a in [math.pi * i / 8 for i in range(9)]]
    for i, (a, b) in enumerate(zip(points, points[1:])):
        k.rod(a, b, 0.06, cane_red if i % 2 else snow[2], 9)
    lantern(k, (0.4, 1.34, 0), 1.5)
    for side in (-1, 1):
        bush(k, (side * 0.09, 1.28, 0.07), (0.1, 0.06, 0.05), 22, fir)
    k.blob((0, 1.28, 0.12), (0.045, 0.045, 0.035), cane_red, 1, 0)
    drift(k, 0.26, 7)


def quilt(k, at, size, roll=0.0):
    """A checked blanket thrown over a seat."""
    x, y, z = at
    wide, thick, deep = size
    for i in range(4):
        for j in range(4):
            mat = (cane_red, snow[2], cane_red, fir[1])[(i + j) % 4]
            k.block((x - wide * 0.375 + i * wide / 4, y, z - deep * 0.375 + j * deep / 4),
                    (wide / 4, thick, deep / 4), mat, 0.006, roll=roll)


def snow_cap(k, a, b, size, count):
    """Snow settled along a top edge."""
    for i in range(count):
        t = (i + 0.5) / count
        r = size * k.rng.uniform(0.8, 1.2)
        k.blob(tuple(a[j] + (b[j] - a[j]) * t for j in range(3)), (r * 1.4, r * 0.6, r), snow[0], 2, 0.08)


def holiday_bench(k):
    """2 by 1: a garlanded park bench with a blanket, sat on from +Z."""
    for x in (-0.66, 0.66):
        for z in (-0.22, 0.22):
            k.rod((x, 0, z), (x, 0.46, z), 0.042, k.timber[0], 7)
        k.rod((x, 0.46, -0.22), (x, 1.06, -0.31), 0.042, k.timber[0], 7)
        k.block((x, 0.66, 0.0), (0.09, 0.06, 0.55), k.timber[1], 0.02)
        k.rod((x, 0.46, 0.22), (x, 0.66, 0.22), 0.03, k.timber[0], 6)
    for i in range(4):
        k.block((0, 0.46, -0.19 + i * 0.13), (1.46, 0.055, 0.12), cane_red, 0.012)
    for i in range(3):
        k.block((0, 0.64 + i * 0.15, -0.26 - i * 0.022), (1.46, 0.13, 0.045), cane_red, 0.012)
    snow_cap(k, (-0.68, 1.04, -0.3), (0.68, 1.04, -0.3), 0.055, 12)
    garland(k, (-0.66, 0.96, -0.25), (0.66, 0.96, -0.25), 0.16)
    quilt(k, (0.48, 0.5, 0.01), (0.34, 0.035, 0.46))
    drift(k, 0.55, 8)


def sled_bench(k):
    """2 by 1: a wooden sled with a cushion, low enough to perch on."""
    for z in (-0.23, 0.23):
        runner = [(-0.66, 0.035, z), (0.4, 0.035, z), (0.64, 0.1, z), (0.72, 0.24, z), (0.62, 0.33, z)]
        k.path(runner, [0.026] * len(runner), k.iron, 7)
        for x in (-0.48, 0.0, 0.42):
            k.rod((x, 0.04, z), (x, 0.27, z), 0.028, k.timber[0], 6)
    for i in range(4):
        k.block((-0.05, 0.29, -0.2 + i * 0.133), (1.2, 0.045, 0.12), k.plank, 0.012)
    k.block((-0.12, 0.35, 0), (0.86, 0.08, 0.42), canvas[0], 0.04)
    quilt(k, (0.36, 0.4, 0), (0.26, 0.03, 0.44))
    k.rod((0.62, 0.33, -0.23), (0.62, 0.33, 0.23), 0.026, k.timber[1], 7)
    k.path([(0.72, 0.24, 0.2), (0.86, 0.05, 0.28), (0.66, 0.02, 0.42)], [0.012] * 3, rope, 5)
    present(k, (-0.82, 0, -0.04), 0.2, 2)
    drift(k, 0.6, 9)


def cosy_chair(k):
    """1 by 1: a deep log armchair with a quilt and a lantern beside it."""
    for x in (-0.32, 0.32):
        for z in (-0.26, 0.24):
            k.rod((x, 0, z), (x, 0.6 if z > 0 else 1.14, z), 0.062, k.timber[1], 8)
        k.rod((x, 0.62, -0.3), (x, 0.62, 0.3), 0.058, k.timber[0], 8)
        k.blob((x, 0.66, 0.29), (0.09, 0.03, 0.09), snow[0], 2, 0.1)
    k.block((0, 0.34, 0.0), (0.62, 0.1, 0.55), k.timber, 0.02)
    k.block((0, 0.43, 0.02), (0.52, 0.11, 0.48), cane_red, 0.05)
    for y in (0.68, 0.86, 1.04):
        k.rod((-0.32, y, -0.27), (0.32, y, -0.27), 0.062, k.timber[1], 8)
    k.block((0, 0.76, -0.19), (0.38, 0.34, 0.11), snow[2], 0.055)
    quilt(k, (0, 1.11, -0.26), (0.48, 0.05, 0.16))
    snow_cap(k, (-0.34, 1.19, -0.27), (0.34, 1.19, -0.27), 0.05, 6)
    lantern(k, (0.46, 0.11, 0.26), 1.2)


def holiday_swing(k):
    """2 by 1: a porch swing under a snowy, lit roof."""
    for x in (-0.84, 0.84):
        for side in (-1, 1):
            k.rod((x, 0, side * 0.4), (x, 1.72, side * 0.06), 0.05, k.timber[0], 8)
        k.rod((x, 0.6, -0.28), (x, 0.6, 0.28), 0.032, k.timber[0], 6)
    k.block((0, 1.74, 0), (1.92, 0.1, 0.12), k.timber, 0.022)
    for i in range(10):
        k.block((-0.81 + i * 0.18, 1.88, 0.02), (0.18, 0.04, 0.7), cane_red if i % 2 else snow[2],
                0.008, pitch=0.14)
    for i in range(13):
        k.blob((-0.86 + i * 0.143, 1.97, -0.16), (0.12, 0.06, 0.16), snow[0], 2, 0.08)
    garland(k, (-0.84, 1.8, 0.33), (0.84, 1.8, 0.33), 0.1)
    for i in range(4):
        k.block((0, 0.55, -0.13 + i * 0.11), (1.36, 0.05, 0.1), k.plank, 0.012)
    for i in range(3):
        k.block((0, 0.73 + i * 0.13, -0.23 - i * 0.022), (1.36, 0.11, 0.035), k.plank, 0.012)
    for x in (-0.68, 0.68):
        k.block((x, 0.74, -0.03), (0.08, 0.045, 0.44), k.timber, 0.014)
        k.rod((x, 0.55, 0.15), (x, 0.74, 0.15), 0.025, k.timber, 6)
        for z in (-0.16, 0.14):
            k.rod((x, 0.76, z), (x, 1.7, 0), 0.012, k.iron, 5)
    for x, colour in ((-0.45, fir[1]), (0.45, cane_red)):
        k.block((x, 0.74, -0.14), (0.3, 0.27, 0.11), colour, 0.05, roll=x * 0.3)
    quilt(k, (0, 0.59, 0.05), (0.36, 0.03, 0.4))


def winter_fire(k):
    """A stone fire ring banked with snow; the game lights the flames."""
    k.lathe((0, 0, 0), [(0, 0.42), (0.025, 0.4)], coal, 16)
    for layer, (y, count) in enumerate(((0.09, 11), (0.2, 11))):
        for i in range(count):
            a = math.tau * (i + layer * 0.5) / count
            k.block((math.cos(a) * 0.39, y, math.sin(a) * 0.39), (0.15, 0.13, 0.21), k.stone, 0.035, yaw=-a)
    for i in range(5):
        a = math.tau * i / 5 + 0.2
        k.rod((math.cos(a) * 0.29, 0.07, math.sin(a) * 0.29),
              (math.cos(a) * -0.04, 0.3, math.sin(a) * -0.04), 0.055, k.timber, 9)
    for _ in range(14):
        k.blob((k.rng.uniform(-0.2, 0.2), 0.05, k.rng.uniform(-0.2, 0.2)), (0.04, 0.025, 0.04), flame, 1, 0.3)
    for i in range(16):
        a = math.tau * i / 16
        r = k.rng.uniform(0.09, 0.13)
        k.blob((math.cos(a) * 0.56, 0.02, math.sin(a) * 0.56), (r, 0.06, r), snow[0], 2, 0.1)


def star(k, at, size, kind=0):
    """A parol: a lit five-point star in a bamboo ring, with its two tails."""
    x, y, z = at
    def point(angle, far):
        return (x + math.cos(angle) * far, y + math.sin(angle) * far, z)
    outline = []
    for i in range(5):
        a = math.pi / 2 + math.tau * i / 5
        k.path([(x, y, z), point(a, size)], [size * 0.27, size * 0.02], parol[kind % 3], 6)
        outline += [point(a, size), point(a + math.pi / 5, size * 0.42)]
    for a, b in zip(outline, outline[1:] + outline[:1]):
        k.rod(a, b, size * 0.035, gold, 5)
    ring = [point(math.tau * i / 16, size * 1.06) for i in range(17)]
    k.path(ring, [size * 0.03] * len(ring), bamboo_of(k), 5)
    k.blob((x, y, z + size * 0.2), (size * 0.2, size * 0.2, size * 0.1), parol[(kind + 1) % 3], 2, 0)
    for side in (-1, 1):
        tail = (x + side * size * 0.62, y - size * 0.86, z)
        k.blob(tail, (size * 0.09,) * 3, gold, 1, 0)
        for i in range(5):
            k.rod(tail, (tail[0] + (i - 2) * size * 0.05, tail[1] - size * 0.45, z), size * 0.014,
                  parol[(kind + i) % 3], 4)


def bamboo_of(k):
    return k.plank


def parol_post(k):
    """A bamboo post with a parol hung from its arm."""
    k.lathe((0, 0, 0), [(0, 0.17), (0.08, 0.15), (0.1, 0.06)], k.timber[0], 10)
    k.rod((0, 0.05, 0), (0, 2.0, 0), 0.042, k.plank, 8)
    for y in (0.5, 1.0, 1.5, 2.0):
        k.lathe((0, y - 0.015, 0), [(0, 0.052), (0.03, 0.052)], k.timber[1], 8)
    k.rod((0, 1.96, 0), (0.42, 1.96, 0), 0.028, k.plank, 6)
    k.rod((0, 1.68, 0), (0.24, 1.96, 0), 0.018, k.plank, 5)
    k.rod((0.4, 1.96, 0), (0.4, 1.78, 0), 0.008, rope_of(k), 4)
    star(k, (0.4, 1.46, 0), 0.3)
    drift(k, 0.25, 7)


def rope_of(k):
    return k.timber[2]


def parol_arch(k):
    """2 by 1: a garlanded arch hung with three parols, walked through along Z."""
    for x in (-0.8, 0.8):
        k.lathe((x, 0, 0), [(0, 0.14), (0.1, 0.12), (0.12, 0.05)], k.timber[0], 10)
        k.rod((x, 0.05, 0), (x, 2.1, 0), 0.05, k.plank, 8)
    k.rod((-0.86, 2.1, 0), (0.86, 2.1, 0), 0.045, k.plank, 8)
    garland(k, (-0.8, 2.14, 0.04), (0.8, 2.14, 0.04), 0.12)
    for i, (x, drop, size) in enumerate(((-0.45, 1.72, 0.19), (0.0, 1.66, 0.25), (0.45, 1.72, 0.19))):
        k.rod((x, 2.08, 0), (x, drop + size, 0), 0.007, rope_of(k), 4)
        star(k, (x, drop, 0), size, i)
    drift(k, 0.95, 10)


def christmas_lantern(k):
    """A great candle lantern in a wreath of fir."""
    for i in range(16):
        a = math.tau * i / 16
        bush(k, (math.cos(a) * 0.3, 0.07, math.sin(a) * 0.3), (0.11, 0.07, 0.11), 18, fir)
        if i % 4 == 0:
            k.blob((math.cos(a) * 0.34, 0.14, math.sin(a) * 0.34), (0.045,) * 3, cane_red, 1, 0)
    lantern(k, (0, 0.46, 0), 3.0)
    k.blob((0, 0.84, 0.05), (0.09, 0.05, 0.05), cane_red, 1, 0)
    for side in (-1, 1):
        k.block((side * 0.11, 0.82, 0.05), (0.14, 0.06, 0.03), cane_red, 0.01, roll=side * 0.5)
    drift(k, 0.44, 9)


def series_pole(k):
    """A candy-striped pole with a lantern; the game strings its coloured lights."""
    k.lathe((0, 0, 0), [(0, 0.2), (0.1, 0.17), (0.13, 0.07)], k.stone, 12)
    candy_post(k, 0, 0, 2.5, 0.055)
    k.blob((0, 2.56, 0), (0.09,) * 3, gold, 2, 0)
    k.rod((0, 2.02, 0), (0.3, 2.02, 0), 0.02, k.iron, 6)
    lantern(k, (0.3, 1.82, 0), 1.3)
    for side in (-1, 1):
        bush(k, (side * 0.08, 2.1, 0.06), (0.1, 0.06, 0.05), 22, fir)
    k.blob((0, 2.1, 0.11), (0.045, 0.045, 0.035), cane_red, 1, 0)
    drift(k, 0.28, 7)


def gift_tower(k):
    """Presents stacked high, a gilt star on top."""
    y = 0.0
    for i, size in enumerate((0.5, 0.4, 0.31, 0.23, 0.16)):
        present(k, ((i % 2) * 0.04 - 0.02, y, 0), size, i)
        y += size
    star_at = (0.0, y + 0.13, 0)
    for i in range(5):
        a = math.pi / 2 + math.tau * i / 5
        k.path([star_at, (math.cos(a) * 0.13, star_at[1] + math.sin(a) * 0.13, 0)], [0.04, 0.003], gold, 5)
    present(k, (0.36, 0, 0.2), 0.17, 1)
    present(k, (-0.34, 0, 0.24), 0.13, 2)
    drift(k, 0.45, 9)


def santa_sack(k):
    """A brimming sack of presents, tied back."""
    cloth = material("Sack red", "9E2F2B", 0.8)
    k.blob((0, 0.3, 0), (0.34, 0.32, 0.3), cloth, 3, 0.07)
    k.blob((0.02, 0.56, 0), (0.24, 0.16, 0.22), cloth, 2, 0.08)
    k.lathe((0.02, 0.63, 0), [(0, 0.22), (0.05, 0.23)], gold, 14)
    present(k, (-0.06, 0.62, 0.03), 0.19, 1)
    present(k, (0.13, 0.64, -0.05), 0.15, 2)
    candy_post(k, 0.02, -0.11, 0.98, 0.022)
    present(k, (0.4, 0, 0.14), 0.2, 0)
    present(k, (-0.4, 0, 0.16), 0.14, 2)
    drift(k, 0.45, 8)


PIECES = (
    iron_fence_span, ranch_fence_span, stone_wall, stone_wall_span, brick_wall, brick_wall_span,
    bamboo_fence, bamboo_fence_span, rope_fence, rope_fence_span,
    picket_gate, brick_gate, torii_gate, tiki_gate,
    stone_lantern, water_basin, zen_rocks, tiki_torch, surf_rack, beach_lounger,
    jack_lanterns, corn_stook, cider_barrels,
    holiday_fence, holiday_fence_span, wreath_gate, holiday_tree, gift_stack, snowman, sleigh,
    reindeer, cocoa_stand, candy_lamp,
    holiday_bench, sled_bench, cosy_chair, holiday_swing, winter_fire,
    parol_post, parol_arch, christmas_lantern, series_pole, gift_tower, santa_sack,
)
