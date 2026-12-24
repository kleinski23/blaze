"""Draws the prints for clothes: assets/farm/store/prints/<print>.png, one repeat each.

    python scripts/draw-prints.py [print ...]

Black is the cloth's own colour and white the print's. The game and the store panel colour them.
A repeat is `REPEAT` metres across on the cloth (model-people.py), and every edge must meet the opposite one."""
import json
import struct
import sys
import zlib
from math import atan2, cos, hypot, pi, sin
from pathlib import Path

STORE = Path(__file__).resolve().parents[1] / "assets/farm/store"
SIZE = 128
# Samples each way in a pixel.
FINE = 4


def turned(x, y, a):
    return x * cos(a) - y * sin(a), x * sin(a) + y * cos(a)


# Each motif says whether a point, measured from its middle with y up, is inside it at size 1.
def disc(x, y):
    return hypot(x, y) < 1


def star(x, y):
    a = (atan2(x, y) + pi / 5) % (2 * pi / 5) - pi / 5
    r = hypot(x, y)
    # The straight edge from a point of the star to the notch beside it.
    px, py, nx, ny = 1.0, 0.0, 0.46 * cos(pi / 5), 0.46 * sin(pi / 5)
    qx, qy = r * cos(a), r * abs(sin(a))
    return (nx - px) * (qy - py) - (ny - py) * (qx - px) > 0


def heart(x, y):
    x, y = x * 1.15, y * 1.15 + 0.12
    return (x * x + y * y - 0.62) ** 3 - 1.6 * x * x * y ** 3 < 0


def daisy(x, y):
    r, a = hypot(x, y), atan2(y, x)
    return 0.36 < r < 0.62 + 0.38 * abs(cos(4 * a)) ** 0.7 or r < 0.22


def leaf(x, y):
    """Seven fingers fanned from the stalk."""
    y += 0.42
    if abs(x) < 0.045 and -0.5 < y < 0.1:
        return True
    for lean, long in ((0, 1.40), (32, 1.18), (66, 0.86), (104, 0.52)):
        for side in (-1, 1):
            u, v = turned(x, y, side * lean * pi / 180)
            if 0 < v < long and abs(u) < 0.155 * long * sin(pi * (v / long) ** 0.80) * (1 - 0.13 * (v * 9 % 1)):
                return True
    return False


def moon(x, y):
    return hypot(x, y) < 1 and hypot(x - 0.46, y - 0.18) > 0.80


def flake(x, y):
    for k in range(3):
        u, v = turned(x, y, k * pi / 3)
        v = abs(v)
        if v < 1 and abs(u) < 0.085:
            return True
        # Two short twigs on every arm.
        for at in (0.42, 0.70):
            along = v - at
            if 0 < along < 0.26 and abs(abs(u) - along) < 0.10:
                return True
    return False


def flame(x, y):
    f = (y + 1) / 2
    if not 0 < f < 1:
        return False
    x -= 0.20 * sin(f * 5.0) * f
    wide = 0.62 * sin(pi * f ** 0.62) ** 0.9
    heart_ = (f - 0.08) / 0.46
    hollow = 0 < heart_ < 1 and abs(x) < 0.24 * sin(pi * heart_ ** 0.7)
    return abs(x) < wide and not hollow


def tossed(*motifs):
    """Motifs of (shape, x, y, size, turn) on a repeat one across, wrapped over its edges."""
    def inside(x, y):
        for shape, cx, cy, size, turn in motifs:
            u, v = (x - cx + 0.5) % 1 - 0.5, (y - cy + 0.5) % 1 - 0.5
            if hypot(u, v) < size * 1.5 and shape(*turned(u / size, v / size, turn)):
                return 1
        return 0
    return inside


def gingham(x, y):
    return ((x * 3 % 1 < 0.5) + (y * 3 % 1 < 0.5)) / 2


def waves(x, y):
    return (y * 3 + 0.17 * sin(x * 4 * pi)) % 1 < 0.40


PRINTS = {
    "dots": tossed((disc, 0.25, 0.25, 0.115, 0), (disc, 0.75, 0.75, 0.115, 0)),
    "stripes": lambda x, y: x * 3 % 1 < 0.42,
    "gingham": gingham,
    "checks": lambda x, y: (x * 2 % 1 < 0.5) != (y * 2 % 1 < 0.5),
    "stars": tossed((star, 0.27, 0.28, 0.19, 0.15), (star, 0.76, 0.74, 0.19, -0.2), (disc, 0.75, 0.24, 0.036, 0), (disc, 0.25, 0.77, 0.036, 0)),
    "hearts": tossed((heart, 0.26, 0.27, 0.185, 0.2), (heart, 0.76, 0.76, 0.185, -0.2)),
    "daisies": tossed((daisy, 0.27, 0.28, 0.215, 0.1), (daisy, 0.76, 0.76, 0.215, 0.5), (disc, 0.77, 0.26, 0.036, 0), (disc, 0.25, 0.77, 0.036, 0)),
    "leaves": tossed((leaf, 0.27, 0.27, 0.225, 0.25), (leaf, 0.76, 0.76, 0.225, -0.3)),
    "moons": tossed((moon, 0.27, 0.28, 0.185, 0.2), (star, 0.75, 0.27, 0.105, 0.1), (moon, 0.76, 0.77, 0.185, -0.3), (star, 0.26, 0.76, 0.105, -0.2)),
    "snow": tossed((flake, 0.27, 0.27, 0.225, 0.1), (flake, 0.76, 0.76, 0.225, 0.4), (disc, 0.76, 0.26, 0.036, 0), (disc, 0.26, 0.77, 0.036, 0)),
    "waves": waves,
    "embers": tossed((flame, 0.26, 0.27, 0.215, 0.1), (flame, 0.76, 0.77, 0.215, -0.1), (disc, 0.77, 0.27, 0.036, 0), (disc, 0.26, 0.78, 0.036, 0)),
}


def picture(inside):
    rows = bytearray()
    for j in range(SIZE):
        rows.append(0)
        for i in range(SIZE):
            hits = sum(inside((i + (a + 0.5) / FINE) / SIZE, 1 - (j + (b + 0.5) / FINE) / SIZE) for a in range(FINE) for b in range(FINE))
            rows.append(round(255 * hits / FINE ** 2))
    chunk = lambda name, data: struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))
    # Eight bits of grey.
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 0, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b""))


names = json.loads((STORE / "catalog.json").read_text(encoding="utf-8"))["prints"]
assert set(names) == set(PRINTS), set(names) ^ set(PRINTS)
(STORE / "prints").mkdir(exist_ok=True)
for name in sys.argv[1:] or PRINTS:
    (STORE / "prints" / f"{name}.png").write_bytes(picture(PRINTS[name]))
