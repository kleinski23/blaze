"""Pictures for the store: every item in assets/farm/store/catalog.json, worn by the farmer.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-store.py -- [--dyes | --prints] [item ...]

With --dyes it makes the pictures the page colours for itself instead, <item>-dye.webp: a strip of
squares, first the farmer with every area of the item black, then each area alone in white.
Light adds up, so the first plus each area times its colour is the picture in those colours.

With --prints it makes <item>-print.webp, for items that take prints: where each point lies on the
print, across in red and up in green, with blue wherever there is cloth to print.

A legendary's upgrades have pictures of their own, <item>-<design>.webp and the same endings after it.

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
# The upgrades stand further out than the item does.
WIDER = {"emberwing": (1.10, 2.10, 183), "harvest-crown": (1.72, 1.12, 24)}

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
    middle, tall, angle = item.get("frame") or FRAME_BY_ITEM.get(item["id"], FRAMES[item.get("slot", "outfit")])
    people["shoot"](path, angle, middle, tall)


def taken(item):
    """The same shot as numbers, bottom row first."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "shot.png"
        shot(path, item)
        image = bpy.data.images.load(str(path))
        data = np.empty(SIZE * SIZE * 4, np.float32)
        image.pixels.foreach_get(data)
        bpy.data.images.remove(image)
    return data.reshape(SIZE, SIZE, 4)


def keep(data, name, quality, alpha=False):
    made = bpy.data.images.new("made", data.shape[1], data.shape[0], alpha=alpha)
    made.alpha_mode = "STRAIGHT"
    made.pixels.foreach_set(np.clip(data, 0, 1).astype(np.float32).ravel())
    made.file_format = "WEBP"
    made.save(filepath=str(STORE / name), quality=quality)


def bright(c):
    return np.where(c <= 0.04045, c / 12.92, ((np.maximum(c, 0) + 0.055) / 1.055) ** 2.4)


def shown(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def spread(light, wide):
    """`light` blurred over about `wide` pixels."""
    reach = np.arange(-3 * wide, 3 * wide + 1)
    bell = np.exp(-reach ** 2 / (2 * wide ** 2))
    bell /= bell.sum()
    for axis in (0, 1):
        light = np.apply_along_axis(lambda row: np.convolve(row, bell, "same"), axis, light)
    return light


class Pots:
    """The colours of all the paints in the scene, to change and put back."""

    def __init__(self):
        self.first = {made: tuple(made.node_tree.nodes["blend"].inputs["B"].default_value)
                      for made in bpy.data.materials if made.use_nodes and "blend" in made.node_tree.nodes}

    def fill(self, choose):
        for made, color in self.first.items():
            made.node_tree.nodes["blend"].inputs["B"].default_value = choose(made, color)


WHITE, BLACK = (1, 1, 1, 1), (0, 0, 0, 1)


def halos(item, paints, glow, pots):
    """How much light each glowing paint throws round itself, at every point."""
    out = {}
    bpy.context.scene.render.film_transparent = False
    for name, strength in glow.items():
        if name not in paints:
            continue
        pots.fill(lambda made, _: WHITE if made == paints[name] else BLACK)
        seen = bright(taken(item)[:, :, 0])
        out[name] = strength * (0.55 * spread(seen, 5) + 0.50 * spread(seen, 14))
    pots.fill(lambda made, color: color)
    return out


def picture(item, name, paints, glow):
    """The item in its first colours, on nothing."""
    scene = bpy.context.scene
    scene.render.image_settings.file_format, scene.render.image_settings.color_mode = "PNG", "RGBA"
    pots = Pots()
    light = halos(item, paints, glow, pots) if glow else {}
    scene.render.film_transparent = True
    if not light:
        scene.render.image_settings.file_format, scene.render.image_settings.quality = "WEBP", 86
        return shot(STORE / f"{name}.webp", item)
    data = taken(item)
    alpha = data[:, :, 3]
    lit = bright(data[:, :, :3]) * alpha[:, :, None]
    veil = np.zeros_like(alpha)
    for paint, halo in light.items():
        color = np.array(pots.first[paints[paint]][:3])
        lit += halo[:, :, None] * color
        veil = np.maximum(veil, halo * color.max())
    alpha = 1 - (1 - alpha) * (1 - np.clip(veil, 0, 1))
    whole = np.dstack([shown(lit / np.maximum(alpha, 1e-4)[:, :, None]), alpha])
    keep(whole, f"{name}.webp", 86, True)


def dye_strip(item, name, paints, glow):
    """The layers `draw` in store-dyes.js adds up."""
    settings = bpy.context.scene.render.image_settings
    settings.file_format, settings.color_mode = "PNG", "RGB"
    pots = Pots()
    light = halos(item, paints, glow, pots)
    areas = {paints[area]: area for area in item["areas"]}
    squares = []
    for area in (None, *item["areas"]):
        pots.fill(lambda made, color: (BLACK if made in areas else color) if area is None else WHITE if made == paints[area] else BLACK)
        square = taken(item)[:, :, :3]
        if light:
            square = bright(square)
            for paint, halo in light.items():
                if area is None and paint not in item["areas"]:
                    square += halo[:, :, None] * np.array(pots.first[paints[paint]][:3])
                elif paint == area:
                    square += halo[:, :, None]
            square = shown(square)
        squares.append(np.dstack([square, np.ones((SIZE, SIZE))]))
    pots.fill(lambda made, color: color)
    keep(np.concatenate(squares, axis=1), f"{name}-dye.webp", 90)


def print_map(item, name, paints):
    """Where every point of the cloth lies on a print."""
    scene = bpy.context.scene
    scene.render.image_settings.file_format, scene.render.image_settings.color_mode = "PNG", "RGB"
    # One clean sample for each pixel: these are places, not colours.
    scene.view_settings.view_transform, scene.eevee.taa_render_samples, scene.render.filter_size = "Raw", 1, 0
    cloth = [paints[area] for area in item["prints"]]
    for made in Pots().first:
        nodes, links = made.node_tree.nodes, made.node_tree.links
        out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
        flat = nodes.new("ShaderNodeEmission")
        flat.inputs["Color"].default_value = BLACK
        links.new(flat.outputs[0], out.inputs["Surface"])
        if made not in cloth:
            continue
        place, apart, join = nodes.new("ShaderNodeUVMap"), nodes.new("ShaderNodeSeparateXYZ"), nodes.new("ShaderNodeCombineColor")
        links.new(place.outputs[0], apart.inputs[0])
        for k in range(2):
            part = nodes.new("ShaderNodeMath")
            part.operation = "FRACT"
            links.new(apart.outputs[k], part.inputs[0])
            links.new(part.outputs[0], join.inputs[k])
        join.inputs[2].default_value = 1
        links.new(join.outputs[0], flat.inputs["Color"])
    # Quality 100 keeps every value.
    keep(taken(item), f"{name}-print.webp", 100)


def main():
    wanted = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    catalog = json.loads((STORE / "catalog.json").read_text(encoding="utf-8"))
    farmer = people["CAST"]["player"]
    dyes, prints = "--dyes" in wanted, "--prints" in wanted
    wanted = [name for name in wanted if not name.startswith("--")]
    for item in [{"id": "farmer"}, *catalog["items"]]:
        if wanted and item["id"] not in wanted:
            continue
        if (dyes and "areas" not in item) or (prints and "prints" not in item):
            continue
        bare = item["id"] == "farmer"
        for design, more in zip(catalog["designs"], ({}, *item.get("upgrades", ()))):
            if prints and design["id"] and "parts" not in more:
                continue
            if more.get("parts"):
                item = {**item, "frame": WIDER.get(item["id"])}
            name = "-".join(filter(None, (item["id"], design["id"])))
            rig = people["dressed"](farmer, None if bare else kept_parts(item, catalog, farmer))
            paints = {} if bare else put_on(rig, item["parts"] + more.get("parts", []), item["colors"])
            people["pose"](rig)
            people["stage"]((SIZE, SIZE), "#000000" if dyes or prints else None)
            if dyes:
                dye_strip(item, name, paints, more.get("glow", {}))
            elif prints:
                print_map(item, name, paints)
            else:
                picture(item, name, paints, more.get("glow", {}))


main()
