"""Regression checks for complete, isolated atlas subjects."""
import importlib.util
from pathlib import Path
import unittest
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

spec = importlib.util.spec_from_file_location("slicer", Path(__file__).with_name("slice-generated-item-atlases.py"))
slicer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(slicer)


class AtlasCuts(unittest.TestCase):
    def test_off_grid_subject_stays_whole_and_neighbor_excluded(self):
        image = Image.new("RGBA", (800, 800))
        draw = ImageDraw.Draw(image)
        for row in range(8):
            for column in range(8):
                x, y = column * 100 + 30, row * 100 + 30
                draw.rectangle((x, y, x + 40, y + 40), fill=(20, 190, 30, 255))
        # Slot (0, 0) is taller than its cell's margin and crosses the even-grid line.
        draw.rectangle((30, 30, 70, 70), fill=(0, 0, 0, 0))
        draw.rectangle((35, 10, 65, 115), fill=(210, 90, 30, 255))
        draw.rectangle((30, 130, 70, 170), fill=(0, 0, 0, 0))
        draw.rectangle((30, 140, 70, 180), fill=(20, 190, 30, 255))
        cut = slicer.cut(image)[(0, 0)]
        pixels = np.array(cut)
        solid = pixels[:, :, 3] > 0
        self.assertTrue(np.all(pixels[:, :, 0][solid] > pixels[:, :, 1][solid]))
        box = cut.getbbox()
        self.assertEqual(box[3] - box[1], 106)

    def test_finished_products_have_one_complete_subject_and_padding(self):
        for path in sorted((slicer.ROOT / "assets/farm/items/finished-products").glob("*.png")):
            with self.subTest(sprite=path.name):
                image = Image.open(path).convert("RGBA")
                alpha = np.array(image)[:, :, 3]
                _, count = ndimage.label(alpha >= 24, structure=np.ones((3, 3)))
                self.assertEqual(count, 1)
                self.assertFalse(np.any(alpha[[0, -1], :]))
                self.assertFalse(np.any(alpha[:, [0, -1]]))


if __name__ == "__main__":
    unittest.main()
