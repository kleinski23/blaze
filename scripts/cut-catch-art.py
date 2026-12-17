"""Build catch portraits and the 8x6 inventory atlas in SPECIES order."""
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

icons = Path(__file__).resolve().parents[1] / "assets/farm/icons"
out = icons / "catch"
out.mkdir(exist_ok=True)
names = (
    "perch", "mackerel", "snapper", "sardine",
    "tilapia", "catfish", "barracuda", "grouper",
    "mahi", "tuna", "koi", "marlin",
    "bluegill", "pumpkinseed", "brook-trout", "rainbow-trout",
    "copper-carp", "northern-pike", "largemouth-bass", "roach",
    "walleye", "crimson-betta", "silver-arowana", "blue-discus",
    "clownfish", "blue-tang", "butterflyfish", "purple-angelfish",
    "parrotfish", "pink-wrasse", "lionfish", "spotted-puffer",
    "triggerfish", "squirrelfish", "gold-emperor", "moorish-idol",
    "yellow-boxfish", "coral-trout", "flying-fish", "red-salmon",
    "sailfish", "wahoo", "gold-trevally", "orange-roughy",
    "anglerfish", "lanternfish", "dragonfish", "moonfish",
)
# Cell-to-save index in each painted sheet.
sheets = {
    "freshwater": [0, 12, 13, 4, 5, 14, 15, 16, 17, 18, 19, 20, 10, 21, 22, 23],
    "reef": [2, 7, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37],
    "ocean": [3, 1, 6, 8, 9, 11, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47],
}

def split_sheet(path):
    sheet = np.array(Image.open(path).convert("RGBA"))
    labels, count = ndimage.label(sheet[..., 3] > 128)
    bounds = ndimage.find_objects(labels)
    portraits = {}
    for label, (ys, xs) in enumerate(bounds, 1):
        if xs.stop - xs.start < sheet.shape[1] / 8:
            continue
        row = (ys.start + ys.stop) * 2 // sheet.shape[0]
        col = (xs.start + xs.stop) * 2 // sheet.shape[1]
        index = row * 4 + col
        if index in portraits:
            raise ValueError(f"Multiple fish in cell {index}")
        # Keep the original antialiased edge without picking up a neighbouring tail.
        mask = ndimage.binary_dilation(labels == label, iterations=2)
        rgba = sheet.copy()
        rgba[~mask] = 0
        fish = Image.fromarray(rgba)
        portraits[index] = fish.crop(fish.getbbox())

    if set(portraits) != set(range(16)):
        raise ValueError(f"Missing fish in cells {sorted(set(range(16)) - portraits.keys())}")
    return portraits


portraits = {}
for key, indices in sheets.items():
    cells = split_sheet(icons / f"{key}-4x4.png")
    for cell, index in enumerate(indices):
        portraits[index] = cells[cell]

if set(portraits) != set(range(len(names))):
    raise ValueError("Fish atlas must cover every species exactly once")

size = 192
atlas = Image.new("RGBA", (8 * size, 6 * size))
for index, name in enumerate(names):
    fish = portraits[index]
    fish.save(out / f"{name}.webp", lossless=True)
    fish.thumbnail((size - 6, size - 6), Image.Resampling.LANCZOS)
    row, col = divmod(index, 8)
    atlas.paste(fish, (col * size + (size - fish.width) // 2, row * size + (size - fish.height) // 2))
atlas.save(icons / "catch-atlas.webp", lossless=True)
