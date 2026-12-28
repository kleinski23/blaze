"""Makes the opening pictures from screenshots of the farm: the title, wide and tall, and the camp
behind the farmer on the character page, which gets the blur of a lens.

    python scripts/dress-title.py WIDE.png TALL.png CAMP.png

How to take the three is in doc/art-style.md."""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[1]
OPENING = ROOT / "assets/farm/ui/opening"


def blend(a, b, t):
    return a + (b - a) * t[..., None]


def camp(path):
    """Sharp on the ground where the farmer stands, softer the further behind them it is."""
    picture = Image.open(path).convert("RGB").resize((1600, 900), Image.LANCZOS)
    down = np.linspace(0, 1, 900)[:, None].repeat(1600, 1)
    out = np.asarray(picture).astype(float)
    for reach, first, last in ((2, 0.99, 0.95), (4, 0.95, 0.88), (6, 0.88, 0.76)):
        # Bright lamps spread, as they do in a lens.
        linear = (np.asarray(picture) / 255.0) ** 2.6
        y, x = np.mgrid[-reach : reach + 1, -reach : reach + 1]
        disc = (x * x + y * y <= (reach + 0.4) ** 2).astype(float)
        soft = np.stack([ndimage.convolve(linear[..., i], disc / disc.sum(), mode="nearest") for i in range(3)], 2)
        out = blend(out, soft ** (1 / 2.6) * 255, ((first - down) / (first - last)).clip(0, 1))
    return Image.fromarray(out.clip(0, 255).astype("uint8")).filter(ImageFilter.GaussianBlur(0.6))


if __name__ == "__main__":
    wide, tall, behind = sys.argv[1:]
    Image.open(wide).convert("RGB").save(OPENING / "vista.webp", quality=82, method=6)
    Image.open(tall).convert("RGB").save(OPENING / "vista-tall.webp", quality=84, method=6)
    scene = camp(behind)
    scene.save(OPENING / "camp.webp", quality=80, method=6)
    scene.save(ROOT / "assets/farm/people/camp.jpg", quality=86)
