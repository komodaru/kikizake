from pathlib import Path
import unittest

from catalog import Catalog
import windows
import wicconv_results as conv


ROOT = Path(__file__).resolve().parents[2]


class WicConversionResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "wicconv")
        cls.output = windows.probe_output(ROOT, "wicconv", "32")
        cls.rows = conv.bind(cls.source, cls.output)

    def test_identity(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "wicconv"), conv.SOURCE)
        self.assertEqual(len(self.rows), 1279)
        self.assertEqual(len(set(self.rows)), len(self.rows))
        self.assertEqual(len({n for _, _, n, _ in self.rows}), 919)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        ids = set()
        lines = self.source.splitlines()
        for api, site, n, reply in self.rows:
            self.assertIn(api + "(", lines[site - 1])
            self.assertEqual(self.output[n - 1], (n, reply))
            self.assertFalse(reply.startswith("image "))
            self.assertEqual(len(catalog.resolve(api)), 1)
            ids.update(catalog.resolve(api))
            if api.endswith("_CopyPixels"):
                self.assertEqual(catalog.resolve(api), catalog.resolve("IWICBitmapSource_CopyPixels"))
        self.assertEqual(len(ids), 21)

    def test_fields(self):
        self.assertEqual({a for a, _, n, _ in self.rows if n == 45}, {"IWICBitmap_SetPalette"})
        self.assertEqual([s for _, s, n, _ in self.rows if n == 26], [70, 76])
        self.assertEqual([s for _, s, n, _ in self.rows if n == 154], [147, 149, 151])
        self.assertEqual([n for _, s, n, _ in self.rows if s == 183], list(range(170, 938)))
        self.assertFalse({s for _, s, _, _ in self.rows} & {71, 119, 181, 211, 228, 238})

    def test_reject_changed_call_or_bytes(self):
        with self.assertRaises(ValueError):
            conv.bind(self.source.replace("IWICBitmap_SetPalette(b, p)", "0"), self.output)
        for n in (2, 25, 26, 45, 52, 98, 110, 154, 170, 937, 938, 944):
            changed = self.output.copy()
            changed[n - 1] = (n, self.output[n - 1][1] + "0")
            with self.subTest(line=n), self.assertRaises(ValueError):
                conv.bind(self.source, changed)
        for changed in (self.output[:-1], self.output + self.output[-1:], self.output[::-1]):
            with self.assertRaises(ValueError):
                conv.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
