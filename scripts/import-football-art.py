"""Cut the approved football art packs into runtime assets (requires Pillow).

python scripts/import-football-art.py H:/Football-Club-Art/Blaze-Town-01 H:/Football-Club-Art/Badge-Creator-01
The source PNGs remain in the artist's pack; only game-sized copies are shipped.
"""
import argparse
import json
from pathlib import Path

from PIL import Image


OUT = Path(__file__).resolve().parent.parent / "assets/farm/football"


def save(image, name, size=None):
    if size:
        image = image.copy()
        image.thumbnail(size, Image.Resampling.LANCZOS)
    target = OUT / name
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.suffix == ".webp":
        image.save(target, lossless=True, method=6)
    else:
        image.save(target, optimize=True)


def sheet(pack, filename, names, columns):
    image = Image.open(pack / filename).convert("RGBA")
    rows = len(names) // columns
    for i, name in enumerate(names):
        x, y = i % columns, i // columns
        bounds = (round(x * image.width / columns), round(y * image.height / rows),
                  round((x + 1) * image.width / columns), round((y + 1) * image.height / rows))
        save(image.crop(bounds), f"art/{name}.png", (128, 128))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("club_pack", type=Path)
    parser.add_argument("badge_pack", type=Path)
    args = parser.parse_args()
    pack = args.club_pack
    for club, source in [("blaze", "blaze"), ("town", "town"), ("harbour", "rovers"),
                         ("foundry", "foundry"), ("summit", "summit")]:
        save(Image.open(pack / f"club-{source}-emblem.png").convert("RGBA"),
             f"crest-{club}.png", (256, 256))

    # Four 3:1 boards become one 12:1 repeat. Geometry uses this same aspect ratio.
    sponsors = ["cinder-cola", "tideline-sport", "valley-dairy", "cedar-works"]
    boards = Image.new("RGB", (3072, 256), "#f7f1e1")
    for i, sponsor in enumerate(sponsors):
        image = Image.open(pack / f"ad-{sponsor}.png").convert("RGBA")
        image.thumbnail((768, 256), Image.Resampling.LANCZOS)
        boards.paste(image, (i * 768, 0), image)
    save(boards, "sponsor-boards.png")

    actions = ["shoot", "pass", "lob", "dash", "tackle", "skill", "pause", "camera", "replay"]
    sheet(pack, "football-action-glyphs-3x3.png", actions, 3)
    management = ["ball", "training", "tactics", "calendar", "scout", "contract", "coins",
                  "medical", "stadium", "transfer", "sponsor", "kit", "cup", "supporters",
                  "stopwatch", "captain"]
    sheet(pack, "club-management-icons-4x4.png", management, 4)

    hud = Image.open(pack / "football-hud-components.png").convert("RGBA")
    cuts = {"score-strip": (0, 45, 1760, 194), "goal-ribbon": (75, 205, 1700, 345),
            "name-plate": (25, 365, 585, 487), "ours-plate": (605, 365, 1170, 487),
            "theirs-plate": (1190, 365, 1755, 487), "meter-track": (20, 563, 659, 681),
            "meter-track-blue": (20, 707, 659, 824), "meter-orange": (675, 588, 1080, 664),
            "meter-blue": (675, 728, 1080, 805), "touch-ball": (1110, 508, 1278, 684),
            "joystick": (1470, 542, 1752, 826)}
    for name, bounds in cuts.items():
        save(hud.crop(bounds), f"art/{name}.png")
    sheet(pack, "supporter-scarves-pennants.png",
          ["blaze-scarf", "town-scarf", "blaze-pennant", "town-pennant"], 2)

    library = []
    for filename in sorted(args.badge_pack.glob("*.png")):
        image = Image.open(filename).convert("RGBA")
        if image.width % 6 or image.height % 6:
            raise ValueError(f"{filename}: badge sheets must divide exactly into 6x6 cells")
        name = f"brand/{filename.stem}.webp"
        save(image, name)
        library.append({"image": name, "columns": 6, "rows": 6,
                        "cellWidth": image.width // 6, "cellHeight": image.height // 6,
                        "recolorable": True})
    if len(library) != 5:
        raise ValueError("Expected all five approved badge component sheets")
    manifest = {"version": 1, "clubs": ["blaze", "town", "harbour", "foundry", "summit"],
                "sponsors": sponsors, "actions": actions, "management": management,
                "hud": list(cuts), "badgeSheets": library}
    (OUT / "art.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print("Imported five club crests, four sponsors, HUD cuts, icons and 180 badge components.")


if __name__ == "__main__":
    main()
