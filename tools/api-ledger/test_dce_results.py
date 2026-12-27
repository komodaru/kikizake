from pathlib import Path
import unittest

from catalog import Catalog
import dce_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class DeviceContexts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "dce")
        cls.output = windows.probe_output(ROOT, "dce", "32")
        cls.rows = windows.reviewed_x86(ROOT, "dce")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 43)
        self.assertEqual(len({r[0] for r in self.rows}), 15)
        self.assertEqual(len({r[2] for r in self.rows}), 21)
        for name, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))
            self.assertLessEqual(ln, 25)
            self.assertNotIn(ln, (3, 18))

    def test_paint_and_clip(self):
        paint = [(site, ln) for api, site, ln, _ in self.rows if api == "BeginPaint"]
        self.assertEqual(paint, [(127, 17), (134, 20)])
        clips = {ln: text for api, _, ln, text in self.rows if api == "GetClipBox"}
        for ln in (7, 10, 11, 16, 19):
            self.assertTrue(clips[ln].endswith("clip 2 (10,10)-(20,20)"))
        self.assertTrue(clips[21].endswith("clip 2 client"))
        self.assertEqual(clips[25], "scroll: paint inside the clip 1")

    def test_changed_recording(self):
        with self.assertRaises(ValueError):
            dce_results.bind(self.source.replace("GetClipBox(", "GetRgnBox("), self.output)
        for bad in [self.output[:-1], self.output[::-1], [(1, "cache: ")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                dce_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
