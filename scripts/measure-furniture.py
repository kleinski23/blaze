"""Measures the indoor furniture for the pointer: half its width, its height and half its depth.

Run after adding a piece to src/farm/catalogue.rs or changing its model:
    python scripts/measure-furniture.py
"""
import json
import re
import struct
from itertools import product
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
LARGEST = {5120: 127, 5121: 255, 5122: 32767, 5123: 65535}


def local(node):
    if "matrix" in node:
        return np.array(node["matrix"]).reshape(4, 4).T
    x, y, z, w = node.get("rotation", (0, 0, 0, 1))
    turn = np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ])
    at = np.eye(4)
    at[:3, :3] = turn * node.get("scale", (1, 1, 1))
    at[:3, 3] = node.get("translation", (0, 0, 0))
    return at


def size(path):
    data = path.read_bytes()
    gltf = json.loads(data[20 : 20 + struct.unpack_from("<I", data, 12)[0]])
    points = []

    def visit(index, above):
        node = gltf["nodes"][index]
        at = above @ local(node)
        if "mesh" in node:
            for part in gltf["meshes"][node["mesh"]]["primitives"]:
                box = gltf["accessors"][part["attributes"]["POSITION"]]
                by = LARGEST[box["componentType"]] if box.get("normalized") else 1
                for corner in product(*zip(box["min"], box["max"])):
                    points.append((at @ [*(c / by for c in corner), 1])[:3])
        for child in node.get("children", ()):
            visit(child, at)

    for root in gltf["scenes"][gltf.get("scene", 0)]["nodes"]:
        visit(root, np.eye(4))
    points = np.array(points)
    reach = np.abs(points).max(axis=0)
    return [round(float(v), 2) for v in (reach[0], points[:, 1].max(), reach[2])]


catalogue = (ROOT / "src/farm/catalogue.rs").read_text(encoding="utf-8")
models = sorted(set(re.findall(r'^ +(?:\.\.)?\w+\("[^"]+", "([^"]+)"', catalogue, re.M)))
lines = [f'  "{model}": {json.dumps(size(ROOT / f"assets/farm/{model}.glb"))}' for model in models]
out = ROOT / "src/farm/furniture-sizes.json"
out.write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding="utf-8", newline="\n")
print(f"{len(models)} models")
