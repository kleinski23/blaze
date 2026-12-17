from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "farm" / "ui" / "generated"
OUT.mkdir(parents=True, exist_ok=True)

SOURCES = {
    "parchment": OUT / "parchment-hud-atlas.png",
    "walnut": OUT / "walnut-hud-atlas.png",
    "icons": OUT / "hud-icons-atlas.png",
}

def trim_background(image: Image.Image) -> Image.Image:
    image = image.convert("RGBA")
    px = image.load()
    w, h = image.size
    todo = [(0, 0)]
    seen = set()
    while todo:
        x, y = todo.pop()
        if (x, y) in seen or x < 0 or y < 0 or x >= w or y >= h:
            continue
        seen.add((x, y))
        r, g, b, a = px[x, y]
        if min(r, g, b) < 214 or max(r, g, b) - min(r, g, b) > 18:
            continue
        px[x, y] = (r, g, b, 0)
        todo.extend(((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))
    bbox = image.getbbox()
    return image.crop(bbox) if bbox else image

def save_crop(source: Image.Image, name: str, box: tuple[int, int, int, int]) -> None:
    trim_background(source.crop(box)).save(OUT / f"{name}.png")

for style in ("parchment", "walnut"):
    source = Image.open(SOURCES[style])
    boxes = {
        "status-wide": (55, 25, 820, 215),
        "dialog-tall": (45, 215, 805, 995),
        "panel-wide": (845, 245, 1470, 585),
        "panel-small": (850, 25, 1470, 235),
        "tooltip": (875, 600, 1440, 765),
        "button-normal": (885, 770, 1435, 875),
        "button-pressed": (885, 875, 1435, 995),
    }
    for name, box in boxes.items():
        save_crop(source, f"{style}-{name}", box)

icons = Image.open(SOURCES["icons"])
names = [
    ["close", "minimize", "maximize", "expand", "close", "minimize", "maximize", "expand"],
    ["back", "forward", "up", "down", "back", "forward", "up", "down"],
    ["check", "plus", "minus", "settings", "pause", "play", "bag", "journal"],
    ["map", "chat", "sound", "music", "help", "save", "load", "home"],
    ["leaf", "seed", "water", "coin", "basket", "hammer", "hoe", "shovel"],
    ["hook", "anchor", "compass", "moon", "sun", "lock", "unlock", "warning"],
    ["info", "trash", "star", "heart", "eye", "eye-off", "refresh", "rotate"],
    ["sort", "filter", "menu", "more", "crop", "flower", "fruit", "fish"],
]
cell_w, cell_h = icons.width // 8, icons.height // 8
for row, row_names in enumerate(names):
    for col, name in enumerate(row_names):
        crop = icons.crop((col * cell_w, row * cell_h, (col + 1) * cell_w, (row + 1) * cell_h))
        style = "parchment" if col < 4 else "walnut"
        crop = trim_background(crop)
        crop.save(OUT / f"{style}-icon-{name}.png")
