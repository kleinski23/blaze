"""Pictures for the store: every item in assets/farm/store/catalog.json, worn by the farmer.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- [--dyes] [item ...]

With --dyes it makes the pictures the page colours for itself instead, <item>-dye.webp: a strip of
squares, first the farmer with every area of the item black, then each area alone in white.
Light adds up, so the first plus each area times its colour is the picture in those colours.

The clothes come from model-people.py, which this reads and never changes. Nothing but
assets/farm/store/*.webp is written."""
import json
import sys
import tempfile
from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
STORE = HERE.parent / "assets/farm/store"
# Pixels each way.
SIZE = 360
# Middle, height of the picture in metres, and the angle the farmer is seen from.
FRAMES = {"hat": (1.62, 1.12, 24), "face": (1.50, 0.86, 12), "shoes": (0.22, 0.62, 30),
          "extra": (1.25, 1.10, 24), "back": (1.30, 1.16, 205), "outfit": (0.98, 2.16, 24)}
FRAME_BY_ITEM = {"campfire-guitar": (0.98, 1.9, 205), "parol-gift-pack": (1.25, 1.10, 24),
                 **dict.fromkeys(("dewdrop-wings", "monarch-wings", "dove-wings"), (1.38, 1.44, 183)), "emberwing": (1.36, 1.66, 183)}

source = (HERE / "model-people.py").read_text(encoding="utf-8")
body, call, _ = source.rpartition("\nmain()")
assert call, "model-people.py no longer ends by calling main()"
people = {"__name__": "people", "__file__": str(HERE / "model-people.py")}
exec(compile(body, "model-people.py", "exec"), people)


def kept_parts(item, catalog, farmer):
    """What the farmer keeps on under the item."""
    gone = set(catalog["slots"][item["slot"]]["replaces"])
    parts = ["body.head", "body.arms", *farmer["parts"]]
    if item.get("covers"):
        gone.add(catalog["underHat"]["hides"])
        parts.append(catalog["underHat"]["wears"])
    return [part for part in parts if part not in gone]


def put_on(rig, parts, colors):
    """Adds parts in paints of their own, as the game does, so a hat never recolours a vest."""
    paints = {name: people["material"](name, code) for name, code in people["palette"](colors).items()}
    for paint in paints.values():
        people["cel"](paint)
    for part in parts:
        people["build"](part, rig, paints)
    return paints


def shot(path, item):
    """One picture of an item, from where its slot is best seen."""
    middle, tall, angle = FRAME_BY_ITEM.get(item["id"], FRAMES[item.get("slot", "outfit")])
    people["shoot"](path, angle, middle, tall)


def dye_strip(item, paints):
    """The layers `tint` in store-dyes.js adds up."""
    settings = bpy.context.scene.render.image_settings
    settings.file_format, settings.color_mode = "PNG", "RGB"
    pots = {made: tuple(made.node_tree.nodes["blend"].inputs["B"].default_value)
            for made in bpy.data.materials if made.use_nodes and "blend" in made.node_tree.nodes}
    areas = [paints[name] for name in item["areas"]]
    white, black = (1, 1, 1, 1), (0, 0, 0, 1)
    squares = []
    with tempfile.TemporaryDirectory() as folder:
        for k in range(len(areas) + 1):
            for made, color in pots.items():
                now = (black if made in areas else color) if k == 0 else white if made == areas[k - 1] else black
                made.node_tree.nodes["blend"].inputs["B"].default_value = now
            path = Path(folder) / f"{k}.png"
            shot(path, item)
            square = bpy.data.images.load(str(path))
            data = np.empty(SIZE * SIZE * 4, np.float32)
            square.pixels.foreach_get(data)
            squares.append(data.reshape(SIZE, SIZE, 4))
    strip = np.concatenate(squares, axis=1)
    made = bpy.data.images.new("strip", strip.shape[1], SIZE, alpha=False)
    made.pixels.foreach_set(strip.ravel())
    made.file_format = "WEBP"
    made.save(filepath=str(STORE / f"{item['id']}-dye.webp"), quality=90)


def main():
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    catalog = json.loads((STORE / "catalog.json").read_text(encoding="utf-8"))
    farmer = people["CAST"]["player"]
    dyes = "--dyes" in wanted
    wanted = [name for name in wanted if name != "--dyes"]
    items = [{"id": "farmer"}, *catalog["items"]]
    for item in items:
        if wanted and item["id"] not in wanted:
            continue
        if dyes and "areas" not in item:
            continue
        bare = item["id"] == "farmer"
        rig = people["dressed"](farmer, None if bare else kept_parts(item, catalog, farmer))
        if not bare:
            paints = put_on(rig, item["parts"], item["colors"])
        people["pose"](rig)
        people["stage"]((SIZE, SIZE), "#000000" if dyes else None)
        if dyes:
            dye_strip(item, paints)
            continue
        settings = bpy.context.scene.render.image_settings
        settings.file_format, settings.color_mode, settings.quality = "WEBP", "RGBA", 86
        shot(STORE / f"{item['id']}.webp", item)


main()
