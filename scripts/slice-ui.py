"""Cut the growers sheets into trimmed single sprites in assets/farm/ui/journal/.

Usage: python scripts/slice-ui.py
"""
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

UI = Path(__file__).resolve().parent.parent / "assets/farm/ui"

# sheet -> rows of (names left to right, longest side in pixels, bottom edge of the row)
SHEETS = {
    "growers-journal-sprites.png": [
        ("paper-strip linen-patch tag rule tape", 480, 245),
        ("sprout water sun leaf timer basket", 128, 495),
        ("pressed-leaf bud pouch jar journal shears", 256, 887),
    ],
    "growers-items-badges-sheet.png": [
        ("cloth copper seed-flask mushroom firewood oil", 192, 295),
        ("coat boots gloves compass belt bedroll", 192, 590),
        ("health energy speed strength sight harvest", 128, 887),
    ],
}


def cut(sheet, rows):
    image = Image.open(UI / sheet).convert("RGBA")
    pixels = np.array(image)
    labels, count = ndimage.label(pixels[..., 3] > 24, np.ones((3, 3)))
    sizes = ndimage.sum_labels(np.ones_like(labels), labels, range(1, count + 1))
    centres = ndimage.center_of_mass(labels > 0, labels, range(1, count + 1))
    top = 0
    for names, longest, bottom in rows:
        names = names.split()
        parts = [i for i in range(count) if sizes[i] > 12 and top <= centres[i][0] < bottom]
        top = bottom
        width = image.width / len(names)
        for column, name in enumerate(names):
            members = [i + 1 for i in parts if int(centres[i][1] / width) == column]
            assert members, f"{sheet}: nothing found for {name}"
            mask = ndimage.binary_dilation(np.isin(labels, members), iterations=2)
            piece = pixels.copy()
            piece[~mask] = 0
            sprite = Image.fromarray(piece)
            sprite = sprite.crop(sprite.getchannel("A").getbbox())
            sprite.thumbnail((longest, longest), Image.LANCZOS)
            sprite.save(UI / "journal" / f"{name}.webp", quality=90, method=6)


(UI / "journal").mkdir(exist_ok=True)
for sheet, rows in SHEETS.items():
    cut(sheet, rows)
