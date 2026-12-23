"""Pictures for the store: every item in assets/farm/store/catalog.json, worn by the farmer.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- [item ...]

The clothes come from model-people.py, which this reads and never changes. Nothing but
assets/farm/store/*.webp is written."""
import json
import sys
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
STORE = HERE.parent / "assets/farm/store"
# Middle, height of the picture in metres, and the angle the farmer is seen from.
FRAMES = {"hat": (1.62, 1.12, 24), "face": (1.50, 0.86, 12), "shoes": (0.22, 0.62, 30),
          "extra": (1.25, 1.10, 24), "outfit": (0.98, 2.16, 24)}
FRAME_BY_ITEM = {"campfire-guitar": (0.98, 1.9, 205)}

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


def main():
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    catalog = json.loads((STORE / "catalog.json").read_text(encoding="utf-8"))
    farmer = people["CAST"]["player"]
    items = [{"id": "farmer"}, *catalog["items"]]
    for item in items:
        if wanted and item["id"] not in wanted:
            continue
        bare = item["id"] == "farmer"
        rig = people["dressed"](farmer, None if bare else kept_parts(item, catalog, farmer))
        if not bare:
            put_on(rig, item["parts"], item["colors"])
        people["pose"](rig)
        people["stage"]((360, 360), None)
        settings = bpy.context.scene.render.image_settings
        settings.file_format, settings.color_mode, settings.quality = "WEBP", "RGBA", 86
        middle, tall, angle = FRAME_BY_ITEM.get(item["id"], FRAMES[item.get("slot", "outfit")])
        people["shoot"](STORE / f"{item['id']}.webp", angle, middle, tall)


main()
