from pathlib import Path
import unittest

from catalog import Catalog
import d2d_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class Direct2DProbe(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "d2d")
        cls.output = windows.probe_output(ROOT, "d2d", "32")
        cls.rows = windows.reviewed_x86(ROOT, "d2d")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 29)
        self.assertEqual(len({r[0] for r in self.rows}), 15)
        self.assertEqual(len({r[2] for r in self.rows}), 27)
        self.assertEqual(len({(r[0], r[2]) for r in self.rows}), len(self.rows))
        for name, _, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))

    def test_dpi_readback(self):
        self.assertEqual([ln for name, _, ln, _ in self.rows if name.endswith("_GetDpi")], [6, 7, 8, 21])
        self.assertEqual(self.output[7][1], "SetDpi 48 72: 48 72")
        self.assertFalse(any(text.startswith("image ") for _, _, _, text in self.rows))

    def test_flush_and_end(self):
        self.assertEqual([text.split()[-1] for _, _, ln, text in self.rows if ln in (34, 35, 36, 37)],
                         ["0x88990016", "0", "0x88990016", "0"])

    def test_drift(self):
        with self.assertRaises(ValueError):
            d2d_results.bind(self.source.replace("if (dc && ds && ts)", "if (ds && ts)"), self.output)
        for output in (self.output[:-1], self.output[::-1], [*self.output[:-1], (40, "changed")]):
            with self.assertRaises(ValueError):
                d2d_results.bind(self.source, output)
