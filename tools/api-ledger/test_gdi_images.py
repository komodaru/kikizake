"""Check the exact x86 GDI PNGs and sample the areas attributable to each call."""

from pathlib import Path
import tempfile
import unittest
import zlib

from catalog import Catalog
import gdi_images
import windows


ROOT = Path(__file__).resolve().parents[2]


class GdiImages(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "gdi")
        cls.output = windows.probe_output(ROOT, "gdi", "32")
        cls.rows = gdi_images.bind(cls.source, cls.output)

    def test_sites(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "gdi"), gdi_images.SOURCE)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(set(self.rows)), 16)
        self.assertEqual(len({name for name, *_ in self.rows}), 8)
        self.assertEqual(len({ln for _, _, ln, _ in self.rows}), 7)
        for name, site, ln, result in self.rows:
            self.assertEqual(catalog.resolve(name), {("Windows.Win32.Graphics.Gdi", "Apis", name)})
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, result))
            self.assertEqual(gdi_images.image_path(ROOT, result), f"golden/probes/gdi-32/{result.split()[1]}.png")

    def pixels(self, label):
        ln = gdi_images.SHOTS[label][0]
        data = (ROOT / gdi_images.image_path(ROOT, self.output[ln - 1][1])).read_bytes()
        # The pinned 64 x 64 RGB8 captures have a single IDAT and filter 0.
        self.assertEqual(data[12:29], bytes.fromhex("49484452 00000040 00000040 0802000000"))
        self.assertEqual(data[37:41], b"IDAT")
        pixels = zlib.decompress(data[41:41 + int.from_bytes(data[33:37], "big")])
        self.assertEqual(len(pixels), 193 * 64)
        self.assertEqual(pixels[::193], bytes(64))

        def rgb(x, y):
            start = 193 * y + 1 + 3 * x
            return pixels[start:start + 3].hex()

        return rgb

    def test_brush_clip_and_pixel(self):
        rgb = self.pixels("brushes")
        self.assertEqual([rgb(x, 49) for x in range(3, 11)], ["00ff00", "ff0000"] * 4)
        rgb = self.pixels("clip")
        # Same x, inside the intersected rectangle but outside and inside the ellipse.
        self.assertEqual([rgb(8, 8), rgb(8, 32), rgb(30, 32)], ["404040", "ff8000", "404040"])
        self.assertEqual(self.pixels("patblt_pixels")(62, 62), "fafbfc")

    def test_disjoint_destinations(self):
        rgb = self.pixels("stretchdibits")
        self.assertEqual([rgb(0, 0), rgb(34, 0)], ["e0df20", "0855ad"])
        # Same bottom-up 24-bit source, original and stretched.
        self.assertEqual([rgb(2, 30), rgb(10, 30)], ["eac5a0", "eac5a0"])
        self.assertEqual([rgb(40, 30), rgb(42, 30)], ["ff0000", "ffff00"])
        rgb = self.pixels("alphablend")
        self.assertEqual([rgb(8, 8), rgb(28, 8), rgb(48, 8), rgb(20, 40)],
                         ["445320", "1b5f1a", "22af20", "44695c"])
        rgb = self.pixels("gradientfill")
        self.assertEqual([rgb(32, 10), rgb(20, 40)], ["7f007f", "6b3260"])
        rgb = self.pixels("transparentblt")
        # Source (1,1) is copied on the left and keyed out on the right.
        self.assertEqual([rgb(1, 1), rgb(22, 2), rgb(30, 10)], ["101020", "404040", "505020"])

    def test_reject_changed_inputs(self):
        with self.assertRaises(ValueError):
            gdi_images.bind(self.source.replace("SetPixelV(", "SetPixel("), self.output)
        for output in [self.output[:-1], self.output[::-1], [(1, "")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                gdi_images.bind(self.source, output)
        result = self.output[21][1]
        with self.assertRaises(ValueError):
            gdi_images.image_path(ROOT, result[:-1] + "0")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / gdi_images.image_path(ROOT, result)
            path.parent.mkdir(parents=True)
            with self.assertRaises(ValueError):
                gdi_images.image_path(root, result)
            path.write_bytes((ROOT / gdi_images.image_path(ROOT, result)).read_bytes()[:-1])
            with self.assertRaises(ValueError):
                gdi_images.image_path(root, result)


if __name__ == "__main__":
    unittest.main()
