from pathlib import Path
import unittest

from catalog import Catalog
import windows
import windowlife_results as life


ROOT = Path(__file__).resolve().parents[2]


class WindowLife(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "windowlife")
        cls.output = windows.probe_output(ROOT, "windowlife", "32")
        cls.rows = windows.reviewed_x86(ROOT, "windowlife")

    def test_bindings(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(set(self.rows)), 38)
        self.assertEqual(len({row[0] for row in self.rows}), 19)
        self.assertEqual(len({row[2] for row in self.rows}), 30)
        for api, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(api)), 1, api)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])
            self.assertNotIn(ln, {*range(14, 20), *range(26, 33), 44, 46})

    def test_observations(self):
        def names(n):
            return {api for api, _, ln, _ in self.rows if ln == n}

        self.assertEqual(names(13), set())
        self.assertEqual(names(24), {"GetParent", "IsChild"})
        self.assertEqual(names(36), {"CreateWindowExA", "SendMessageA"})
        self.assertEqual(names(38), {"GetPixel"})
        self.assertEqual(names(40), {"PostThreadMessageA"})
        self.assertEqual(names(41), {"PeekMessageA", "PostMessageA"})
        self.assertEqual(names(45), {"LoadCursorA", "LoadIconA", "LoadImageA"})

    def test_reject_changes(self):
        with self.assertRaises(ValueError):
            life.bind(self.source.replace("IsChild(", "IsWindow("), self.output)
        for changed in [self.output[::-1], self.output[:-1], [(1, "")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                life.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
