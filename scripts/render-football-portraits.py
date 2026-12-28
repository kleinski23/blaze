"""Takes the portraits of the ten footballers for the goal caption and the match cards.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-football-portraits.py

It writes assets/farm/football/portraits.png, `ACROSS` pictures by four rows: Blaze as they are,
Blaze cheering, then Town the same way, everybody by their number in the match. Then
`python scripts/render-football-portraits.py` turns it into the smaller .webp the page shows.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "assets/farm/football/portraits.png"
ACROSS, DOWN = 5, 4
CELL = (300, 300)

try:
    import bpy
except ImportError:
    from PIL import Image

    Image.open(OUT).save(OUT.with_suffix(".webp"), quality=86, method=6)
    OUT.unlink()
    sys.exit()

import numpy as np

sys.path.append(str(HERE))
# The wardrobe and the rig are that script's, which builds everything when it is run by itself.
WARDROBE = HERE / "model-people.py"
source = WARDROBE.read_text(encoding="utf8").removesuffix("\n").removesuffix("main()")
people = {"__file__": str(WARDROBE), "__name__": "people"}
exec(compile(source, str(WARDROBE), "exec"), people)

# How many metres of a figure a picture shows.
TALL = 1.16
CHEERS = (0.35, 0.6, 0.8, 0.45, 0.35)
sheet = np.zeros((DOWN * CELL[1], ACROSS * CELL[0], 4), np.float32)
for index, look in enumerate(people["CAST"]["footballers"]):
    rig = people["dressed"](look)
    people["football"].moves(rig)
    people["stage"](CELL, None)
    scene = bpy.context.scene
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    for turn, clip in enumerate(("idle", "cheer")):
        first, last = bpy.data.actions[clip].frame_range
        share = CHEERS[index % 5] if turn else 0.0
        people["pose"](rig, clip, round(first + (last - first) * share))
        bpy.context.view_layer.update()
        chin = (rig.matrix_world @ rig.pose.bones["mixamorig:Head"].head).z
        path = Path(bpy.app.tempdir) / f"{index}-{turn}.png"
        # Each side looks toward the middle of the picture it is put in.
        people["shoot"](path, 14 if index < 5 else -14, chin + 0.12, TALL, 4.0)
        taken = bpy.data.images.load(str(path))
        taken.colorspace_settings.name = "Non-Color"
        pixels = np.array(taken.pixels[:], np.float32).reshape(CELL[1], CELL[0], 4)
        row = DOWN - 1 - (index // 5 * 2 + turn)
        sheet[row * CELL[1]:(row + 1) * CELL[1], index % 5 * CELL[0]:(index % 5 + 1) * CELL[0]] = pixels

made = bpy.data.images.new("portraits", ACROSS * CELL[0], DOWN * CELL[1], alpha=True)
made.alpha_mode = "STRAIGHT"
made.colorspace_settings.name = "Non-Color"
made.pixels = sheet.ravel()
made.file_format = "PNG"
made.filepath_raw = str(OUT)
made.save()
print("wrote", OUT)
