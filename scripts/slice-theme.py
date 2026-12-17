"""Cut the Tripo theme sheets (assets/farm/ui/theme/source/) into HUD sprites.

Usage: python scripts/slice-theme.py
"""
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

THEME = Path(__file__).resolve().parent.parent / "assets/farm/ui/theme"


def keyed(name):
    """The sheet with its flat backdrop made transparent."""
    rgb = np.array(Image.open(THEME / "source" / f"{name}.png").convert("RGB")).astype(float)
    corner = rgb[2, 2]
    far = np.linalg.norm(rgb - corner, axis=2)
    if corner[1] > 200:  # white sheet: only the white that reaches the border
        labels, _ = ndimage.label(far < 28)
        edge = np.unique(np.concatenate([labels[0], labels[-1], labels[:, 0], labels[:, -1]]))
        backdrop = np.isin(labels, edge[edge > 0])
    else:  # magenta sheet, holes included
        backdrop = far < 130
    alpha = np.clip(ndimage.gaussian_filter((~ndimage.binary_dilation(backdrop)).astype(float), 0.7), 0, 1)
    alpha[backdrop] = 0
    if corner[1] <= 200:
        # pull the magenta cast out of the rim pixels
        rim = ndimage.binary_dilation(backdrop, iterations=4) & ~backdrop
        spill = np.clip(np.minimum(rgb[..., 0], rgb[..., 2]) - rgb[..., 1], 0, None) * rim
        rgb[..., 0] -= spill
        rgb[..., 2] -= spill
    return np.dstack([rgb, alpha * 255]).astype(np.uint8)


def pieces(pixels, names, columns):
    """One box per name, reading the grid left to right, top to bottom."""
    labels, count = ndimage.label(ndimage.binary_dilation(pixels[..., 3] > 40, iterations=3))
    boxes = ndimage.find_objects(labels)
    areas = ndimage.sum_labels(pixels[..., 3] > 40, labels, range(1, count + 1))
    rows = (len(names) + columns - 1) // columns
    height, width = pixels.shape[0] / rows, pixels.shape[1] / columns
    for index, name in enumerate(names):
        row, column = divmod(index, columns)
        members = []
        for i, (ys, xs) in enumerate(boxes):
            cy, cx = (ys.start + ys.stop) / 2, (xs.start + xs.stop) / 2
            if areas[i] > 30 and int(cy / height) == row and int(cx / width) == column:
                members.append(i + 1)
        assert members, f"nothing found for {name}"
        piece = pixels.copy()
        piece[~np.isin(labels, members)] = 0
        image = Image.fromarray(piece)
        yield name, image.crop(image.getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox())


def save(name, image, longest):
    image.thumbnail((longest, longest), Image.LANCZOS)
    image.save(THEME / f"{name}.webp", quality=92, method=6)


save("frame", Image.fromarray(keyed("frame")).crop(Image.fromarray(keyed("frame")).getbbox()), 512)

for name, image in pieces(keyed("times"), "sunrise morning noon afternoon sunset evening night midnight".split(), 4):
    # a clean circle, so dusk purples are never mistaken for the backdrop
    size = min(image.size) - 6
    disc = image.convert("RGB").crop((3, 3, 3 + size, 3 + size))
    y, x = np.ogrid[:size, :size]
    half = (size - 1) / 2
    mask = np.clip(half - np.hypot(x - half, y - half) + 0.5, 0, 1) * 255
    disc.putalpha(Image.fromarray(mask.astype(np.uint8)))
    save(f"time-{name}", disc, 256)

for name, image in pieces(keyed("panels"), "plaque journal tooltip button slot slot-selected".split(), 3):
    save(name, image, 420)

for name, image in pieces(keyed("icons"), "coin leaf can-small satchel hat chat map moon shears pouch".split(), 5):
    save(name, image, 128)

for name, image in pieces(keyed("tools"), "hoe can irrigator mulch flowers hedge".split(), 3):
    save(name, image, 128)
