from pathlib import Path
import unittest

from catalog import Catalog
import keymap_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class KeyMapping(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "keymap")
        cls.output = windows.probe_output(ROOT, "keymap", "32")
        cls.rows = windows.reviewed_x86(ROOT, "keymap")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 309)
        self.assertEqual(len({r[0] for r in self.rows}), 11)
        self.assertEqual(len({r[2] for r in self.rows}), 129)
        self.assertEqual(len({(r[0], r[2]) for r in self.rows}), len(self.rows))
        for name, _, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))

    def test_explicit_states(self):
        self.assertEqual(self.output[98][1], "ToAscii B shift: 1 0xcc42")
        self.assertEqual(self.output[99][1], "ToAscii F2: 0")
        self.assertIn("none 97 shift 65 ctrl 1 caps 65", self.output[82][1])
        self.assertEqual([site for name, site, _, _ in self.rows if name == "ToUnicode"],
                         [58] * 16 + [81] * 12)

    def test_changed_recording(self):
        with self.assertRaises(ValueError):
            keymap_results.bind(self.source.replace("ToAscii(", "ToUnicode("), self.output)
        for bad in [self.output[:-1], self.output[::-1], [(1, "vk ")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                keymap_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
