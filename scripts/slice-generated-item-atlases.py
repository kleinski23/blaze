"""Cut the generated 8x8 item atlases into assets/farm/items, one RGBA sprite per file.

The atlases are not on an exact grid, so row and column positions are measured from
the art itself and every object is assigned whole to its nearest slot.
"""

from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage


ROOT = Path(__file__).resolve().parents[1]
SOURCES = ROOT / "doc" / "art-reference" / "items"
OUT = ROOT / "assets" / "farm" / "items"
ATLASES = {
    "coastal": "coastal-sea",
    "cultivation": "cultivation-production-materials",
    "finished-products": "finished-products-sales",
    "kush-rarity": "kush-rarity-variants",
    "machines": "machines-workshop",
    "tools": "tools-fishing-tiers",
}
# Rows the generator drew with more than eight items: {folder: {row index: count}}.
WIDE_ROWS = {"tools": {7: 10}}
SIZE = 157
PADDING = 8
SOLID = 24


def lines(positions, weights, extent, count=8):
    """Measure the row or column centres (weighted 1-D k-means from an even grid)."""
    centres = (np.arange(count) + 0.5) * extent / count
    for _ in range(50):
        nearest = np.abs(positions[:, None] - centres[None, :]).argmin(axis=1)
        centres = np.array([
            np.average(positions[nearest == i], weights=weights[nearest == i])
            if (nearest == i).any() else centres[i]
            for i in range(count)
        ])
    return centres


def slot_masks(alpha, wide=None):
    """Return {(row, column): mask} covering every object in the atlas exactly once."""
    labels, count = ndimage.label(alpha >= SOLID, structure=np.ones((3, 3)))
    ids = np.arange(1, count + 1)
    areas = ndimage.sum_labels(np.ones_like(labels), labels, ids)
    boxes = ndimage.find_objects(labels)
    keep = areas >= 12
    ids, areas = ids[keep], areas[keep]
    ys = np.array([(boxes[i - 1][0].start + boxes[i - 1][0].stop) / 2 for i in ids])
    xs = np.array([(boxes[i - 1][1].start + boxes[i - 1][1].stop) / 2 for i in ids])
    rows = lines(ys, areas, alpha.shape[0])
    columns = lines(xs, areas, alpha.shape[1])
    row_of = np.abs(ys[:, None] - rows[None, :]).argmin(axis=1)
    masks = {}
    for row in range(8):
        here = row_of == row
        count = (wide or {}).get(row, 8)
        centres = columns if count == 8 else lines(xs[here], areas[here], alpha.shape[1], count)
        for label_id, x in zip(ids[here], xs[here]):
            slot = (row, int(np.abs(centres - x).argmin()))
            masks.setdefault(slot, np.zeros(alpha.shape, bool))[labels == label_id] = True
    return masks


def sprite(image, mask, taken):
    """Lift one slot's pixels, keeping soft edges but nothing that belongs to a neighbour."""
    pixels = np.array(image)
    grown = ndimage.binary_dilation(mask, iterations=2) & ~(taken & ~mask)
    pixels[~grown] = 0
    pixels[pixels[:, :, 3] < 8] = 0
    subject = Image.fromarray(pixels)
    subject = subject.crop(subject.getbbox())
    limit = SIZE - PADDING * 2
    if max(subject.size) > limit:
        subject.thumbnail((limit, limit), Image.Resampling.LANCZOS)
    output = Image.new("RGBA", (SIZE, SIZE))
    output.alpha_composite(subject, ((SIZE - subject.width) // 2, (SIZE - subject.height) // 2))
    return output


def cut(image, wide=None):
    """Cut an atlas into {(row, column): sprite}."""
    masks = slot_masks(np.asarray(image.getchannel("A")), wide)
    taken = np.logical_or.reduce(list(masks.values()))
    return {slot: sprite(image, mask, taken) for slot, mask in masks.items()}


def main() -> None:
    for folder, name in ATLASES.items():
        wide = WIDE_ROWS.get(folder, {})
        sprites = cut(Image.open(SOURCES / f"{name}.png").convert("RGBA"), wide)
        missing = [(r + 1, c + 1) for r in range(8) for c in range(wide.get(r, 8)) if (r, c) not in sprites]
        if missing:
            raise SystemExit(f"{name}: no object found at {missing}")
        (OUT / folder).mkdir(parents=True, exist_ok=True)
        for (row, column), image in sprites.items():
            image.save(OUT / folder / f"r{row + 1:02d}-c{column + 1:02d}.png", optimize=True)
        print(f"{folder}: {len(sprites)}")


if __name__ == "__main__":
    main()
