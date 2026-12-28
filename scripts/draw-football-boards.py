"""Paints the boards round the football pitch, for the village's own shops.

    python scripts/draw-football-boards.py

It writes assets/farm/football/boards.png: `SIGNS` side by side, which repeats along the boards.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "assets/farm/football/boards.png"
SIGNS = [
    ("NIA'S BAKERY", "#f3e6c8", "#a8402c"),
    ("BLAZE FARM", "#c8512b", "#fbf0d8"),
    ("VALLEY FM 98.1", "#22504c", "#f2c14e"),
    ("BRAM'S FISH", "#2f5f86", "#f6ecd6"),
    ("MARISOL'S SEEDS", "#e7b54a", "#3a4a26"),
    ("PLAY FAIR", "#efe4cc", "#22504c"),
]
# Drawn large and brought down, for smooth edges.
WIDE, HIGH, FINE = 2048, 76, 4

sheet = Image.new("RGB", (WIDE * FINE, HIGH * FINE))
draw = ImageDraw.Draw(sheet)
step = WIDE * FINE / len(SIGNS)
font = ImageFont.truetype("ariblk.ttf", 44 * FINE)
for index, (words, back, ink) in enumerate(SIGNS):
    left, right = round(index * step), round((index + 1) * step)
    draw.rectangle((left, 0, right, HIGH * FINE), fill=back)
    for y in (5, HIGH - 9):
        draw.rectangle((left, y * FINE, right, (y + 4) * FINE), fill=ink)
    draw.rectangle((right - 2 * FINE, 0, right + 2 * FINE, HIGH * FINE), fill="#2b2320")
    box = draw.textbbox((0, 0), words, font=font)
    room = step - 40 * FINE
    fit = font if box[2] <= room else ImageFont.truetype("ariblk.ttf", int(44 * FINE * room / box[2]))
    draw.text(((left + right) / 2, HIGH * FINE / 2), words, font=fit, fill=ink, anchor="mm")
sheet.resize((WIDE, HIGH), Image.LANCZOS).save(OUT, optimize=True)
print("wrote", OUT)
