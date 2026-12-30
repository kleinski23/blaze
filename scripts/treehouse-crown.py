"""Gives the Canopy shop the same rounded, leafy puffs as the farm's trees.

Run after `model-shops.py` has exported the shop: python scripts/treehouse-crown.py
The puffs follow `src/canopy.rs`. Running it twice changes nothing.
"""
import json
import math
import struct
from pathlib import Path

import numpy as np

FILE = Path(__file__).resolve().parents[1] / "assets/farm/upgrades/shop-treehouse.glb"
# The mark `grain.wesl` reads off the crown of a tree that is part of a building.
CROWN = 0.97
LEAVES = 330


def read(data):
    size = struct.unpack("<I", data[12:16])[0]
    return json.loads(data[20:20 + size]), data[28 + size:]


def array(doc, blob, index):
    a = doc["accessors"][index]
    view = doc["bufferViews"][a["bufferView"]]
    kind = {5126: "<f4", 5123: "<u2", 5125: "<u4"}[a["componentType"]]
    wide = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.frombuffer(blob, kind, a["count"] * wide, start).reshape(-1, wide)


def lumps(points, faces):
    """Which joined-up lump each triangle belongs to."""
    _, spot = np.unique(points.round(4), axis=0, return_inverse=True)
    spot = spot.ravel()
    parent = list(range(spot.max() + 1))

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for a, b, c in spot[faces]:
        parent[root(b)] = root(a)
        parent[root(c)] = root(a)
    return np.array([root(i) for i in spot[faces[:, 0]]])


def smooth(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def green(n):
    low, high = np.array([0.016, 0.074, 0.018]), np.array([0.082, 0.290, 0.030])
    return low + (high - low) * smooth(0.27 + 0.70 * n[1])


def puff(center, extent, phase):
    points, normals, colors, faces = [], [], [], []
    tint = np.array([1 + 0.12 * math.sin(phase), 1, 1 - 0.10 * math.sin(phase)])
    rows, around = 9, 16
    for row in range(rows + 1):
        turn = (row / rows - 0.5) * math.pi
        for j in range(around):
            a = phase + math.tau * j / around
            n = np.array([math.cos(a) * math.cos(turn), math.sin(turn), math.sin(a) * math.cos(turn)])
            points.append(center + extent * n * (0.91 + 0.045 * math.sin(math.sin(a) * 5 + n[1] * 4)))
            normals.append(n)
            colors.append(green(n) * tint * 0.94)
            if row:
                here, there = row * around + j, row * around + (j + 1) % around
                faces += [(here - around, here, there - around), (there - around, here, there)]
    for j in range(LEAVES):
        t = j * 2.399963 + phase
        y = 1 - (j + 0.5) / LEAVES * 2
        r = math.sqrt(1 - y * y)
        n = np.array([math.cos(t) * r, y, math.sin(t) * r])
        spin, lift, hue = (abs(math.fmod(math.sin(t * k) * 43.7, 1)) for k in (12.9898, 78.233, 37.719))
        side = np.array([-math.sin(t), 0, math.cos(t)])
        up = np.cross(side, n)
        along = side * math.cos(spin * math.tau) + up * math.sin(spin * math.tau) + n * (0.15 + 0.95 * lift)
        along /= np.linalg.norm(along)
        across = np.cross(along, n)
        across /= max(np.linalg.norm(across), 1e-6)
        long = 0.19 + 0.07 * hue
        color = green(n + np.array([0, 0.42 * (spin - 0.5), 0])) * tint * (0.90 + 0.22 * hue)
        first = len(points)
        for far, out in ((0, 0), (0.45, -0.85), (0.85, -0.5), (1, 0), (0.85, 0.5), (0.45, 0.85)):
            points.append(center + (n * (0.87 + 0.05 * hue)) * extent
                          + (along * far * long + across * out * long * 0.36) * extent.mean())
            normals.append(n)
            colors.append(color)
        # Both sides, since the shop's paint shows only one.
        for k in range(1, 5):
            faces += [(first, first + k, first + k + 1), (first, first + k + 1, first + k)]
    return points, normals, colors, faces


def main():
    doc, blob = read(FILE.read_bytes())
    part = doc["meshes"][0]["primitives"][0]
    names = part["attributes"]
    points, normals, uvs, colors = (array(doc, blob, names[k]) for k in ("POSITION", "NORMAL", "TEXCOORD_0", "COLOR_0"))
    faces = array(doc, blob, part["indices"]).reshape(-1, 3).astype(int)
    lump = lumps(points, faces)
    crowns = []
    for one in np.unique(lump):
        mine = lump == one
        if mine.sum() != 80:
            continue
        corners = points[np.unique(faces[mine])]
        shade = colors[np.unique(faces[mine])].mean(0)
        if np.ptp(corners, axis=0).min() > 1 and shade[1] > shade[0] * 1.5:
            crowns.append((one, (corners.min(0) + corners.max(0)) / 2, np.ptp(corners, axis=0) / 2))
    if not crowns:
        print("The crown is already done.")
        return
    faces = faces[~np.isin(lump, [one for one, *_ in crowns])]
    used, faces = np.unique(faces, return_inverse=True)
    faces = faces.reshape(-1, 3)
    points, normals, uvs = points[used], normals[used], uvs[used]
    colors = np.c_[colors[used][:, :3], np.ones(len(used))]
    for i, (_, center, extent) in enumerate(crowns):
        p, n, c, f = map(np.array, puff(center, extent, i * 2.4))
        faces = np.r_[faces, f + len(points)]
        points, normals = np.r_[points, p], np.r_[normals, n]
        uvs = np.r_[uvs, np.c_[p[:, 0] * 0.49, p[:, 1] * 0.72]]
        colors = np.r_[colors, np.c_[c, np.full(len(c), CROWN)]]

    # Everything else in the file is carried over as it was.
    chunks, views = [], []
    fresh = {}
    small = len(points) < 65536
    for index, value, kind in ((names["POSITION"], points, "VEC3"), (names["NORMAL"], normals, "VEC3"),
                               (names["TEXCOORD_0"], uvs, "VEC2"), (names["COLOR_0"], colors, "VEC4"),
                               (part["indices"], faces.reshape(-1, 1), "SCALAR")):
        whole = kind == "SCALAR"
        value = value.astype(("<u2" if small else "<u4") if whole else "<f4")
        a = doc["accessors"][index]
        a.update(count=len(value), type=kind, componentType=(5123 if small else 5125) if whole else 5126)
        a.pop("byteOffset", None)
        a.pop("normalized", None)
        if "min" in a:
            a.update(min=value.min(0).tolist(), max=value.max(0).tolist())
        fresh[a["bufferView"]] = value.tobytes()
    at = 0
    for i, view in enumerate(doc["bufferViews"]):
        start = view.get("byteOffset", 0)
        data = fresh.get(i, blob[start:start + view["byteLength"]])
        views.append({**view, "byteOffset": at, "byteLength": len(data)})
        data += b"\0" * (-len(data) % 4)
        chunks.append(data)
        at += len(data)
    doc["bufferViews"] = views
    doc["buffers"][0]["byteLength"] = at
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    FILE.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + at)
                     + struct.pack("<I4s", len(text), b"JSON") + text
                     + struct.pack("<I4s", at, b"BIN\0") + b"".join(chunks))
    print(f"{len(crowns)} puffs, {len(points)} points")


if __name__ == "__main__":
    main()
