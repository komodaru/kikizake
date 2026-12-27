from pathlib import Path
import unittest

from catalog import Catalog
import menubar_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MenuBar(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "menubar")
        cls.output = windows.probe_output(ROOT, "menubar", "32")
        cls.rows = windows.reviewed_x86(ROOT, "menubar")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 70)
        self.assertEqual(len({r[0] for r in self.rows}), 11)
        for name, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))
            line = self.source.splitlines()[site - 1].strip()
            self.assertTrue(name + "(" in line or line.startswith("show("))

    def test_bar_lags_count(self):
        counts = [ln for name, _, ln, _ in self.rows if name == "GetMenuItemCount"]
        self.assertEqual(counts, [2, 3, 4, 5, 6, 7, 8, 9, 10, 12])
        draws = [(site, ln) for name, site, ln, _ in self.rows if name == "DrawMenuBar"]
        self.assertEqual(draws, [(49, 4), (53, 6)])
        for ln, value in [(3, "1 bar none"), (4, "1 bar one line"),
                          (5, "0 bar one line"), (6, "0 bar none")]:
            self.assertIn("items " + value, self.output[ln - 1][1])

    def test_changed_recording(self):
        with self.assertRaises(ValueError):
            menubar_results.bind(self.source.replace("DrawMenuBar(", "DeleteMenu("), self.output)
        for bad in [self.output[:-1], self.output[::-1], [(1, "no menu: ")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                menubar_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
