"""Check the RGB recordings independently of the printed status rules."""

from pathlib import Path
import runpy
import tempfile
import unittest

from catalog import Catalog
import gdipbrush_images
import windows


ROOT = Path(__file__).resolve().parents[2]


class GdipbrushImages(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "gdipbrush")
        cls.output = windows.probe_output(ROOT, "gdipbrush", "32")
        cls.rows = gdipbrush_images.bind(cls.source, cls.output)
        read = runpy.run_path(str(ROOT / "probes/golden.py"))["png_read"]
        cls.images = {}
        for ln, text in cls.output:
            if text.startswith("image "):
                _, name, w, h, _ = text.split()
                relative = gdipbrush_images.image_path(ROOT, text)
                width, height, rows = read(ROOT / relative)
                if (width, height) != (int(w), int(h)):
                    raise AssertionError(f"wrong extent at {ln}")
                cls.images[name] = rows

    def test_catalog_and_all_images(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "gdipbrush"), gdipbrush_images.SOURCE)
        self.assertEqual(set(self.images), set(gdipbrush_images.IMAGE_SHA256))
        self.assertEqual(len(self.images), 67)
        self.assertEqual(len(self.rows), 211)
        self.assertEqual(len({row[2] for row in self.rows}), 67)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for api, site, ln, text in self.rows:
            matches = catalog.resolve(api)
            self.assertEqual(len(matches), 1, api)
            keys.update(matches)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])
        self.assertEqual(len(keys), 11)

    def test_hatch_origins(self):
        base = self.images["hatch4"]
        for label, ox, oy in (("origin_3_6", 3, 6), ("origin_m7_m4", -7, -4)):
            for y, row in enumerate(self.images[label]):
                for x in range(8):
                    src = (x - ox) % 8 * 3
                    self.assertEqual(row[x*3:x*3+3], base[(y-oy) % 8][src:src+3])

    def test_changes_between_fills(self):
        # RGB at (1, 0) distinguishes all three applications of the same
        # line brush, and the rotated and scaled variants of the texture.
        expected = {"grad_diag": "f70008", "grad_blend": "e6001a", "grad_preset": "e51b00",
                    "texture": "600000", "texture_rot180": "c00000", "texture_x2": "300000"}
        for label, rgb in expected.items():
            self.assertEqual(self.images[label][0][3:6].hex(), rgb, label)
        self.assertNotEqual(self.images["texture_flipxy"], self.images["texture"])
        self.assertEqual(self.images["grad_wrap0"], self.images["grad_wrap2"])
        self.assertEqual(self.images["grad_wrap1"], self.images["grad_wrap3"])
        self.assertNotEqual(self.images["grad_wrap0"], self.images["grad_wrap1"])
        for api, ln in (("GdipSetLineBlend", 343), ("GdipSetLinePresetBlend", 345),
                        ("GdipRotateTextureTransform", 372), ("GdipScaleTextureTransform", 374)):
            self.assertEqual([n for name, _, n, _ in self.rows if name == api], [ln])

    def test_missing_or_substituted_png(self):
        descriptor = "image texture_rot180 7 5 0"
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            relative = gdipbrush_images.image_path(ROOT, descriptor)
            target = root / relative
            target.parent.mkdir(parents=True)
            with self.assertRaises(ValueError):
                gdipbrush_images.image_path(root, descriptor)
            # A valid 7x5 PNG from another shot must also fail.
            target.write_bytes((ROOT / relative).with_name("texture.png").read_bytes())
            with self.assertRaises(ValueError):
                gdipbrush_images.image_path(root, descriptor)
        for bad in ("image ../texture 7 5 0", "image texture 7 5 1", "image texture 5 7 0"):
            with self.assertRaises(ValueError):
                gdipbrush_images.image_path(ROOT, bad)

    def test_reject_changed_source_status_or_descriptor(self):
        with self.assertRaises(ValueError):
            gdipbrush_images.bind(self.source.replace("GdipSetLineBlend(b, fac", "invalid(b, fac"), self.output)
        for ln, text in ((342, "grad_blend fill 2"), (343, "image grad_diag 16 16 2"),
                         (374, "image texture_x2 7 5 1"), (376, "image texture_flipxy 7 5 0 extra")):
            altered = self.output.copy()
            altered[ln - 1] = ln, text
            with self.subTest(line=ln), self.assertRaises(ValueError):
                gdipbrush_images.bind(self.source, altered)


if __name__ == "__main__":
    unittest.main()
