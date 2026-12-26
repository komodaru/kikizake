from pathlib import Path
import unittest

from catalog import Catalog
import cfgmgr_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class ConfigurationManager(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "cfgmgr")
        cls.output = windows.probe_output(ROOT, "cfgmgr", "32")
        cls.rows = windows.reviewed_x86(ROOT, "cfgmgr")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 57)
        self.assertEqual(len({r[0] for r in self.rows}), 10)
        self.assertEqual(len({r[2] for r in self.rows}), 57)
        self.assertEqual(len({(r[0], r[2]) for r in self.rows}), len(self.rows))
        for name, _, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))

    def test_error_output(self):
        self.assertEqual(self.output[12][1], "size(NULL class) = 0x13 len 0")
        self.assertEqual(self.output[14][1], "size(flags 2) = 0x4 len 77")
        self.assertEqual([ln for name, _, ln, text in self.rows
                          if name == "CM_MapCrToWin32Err" and text.endswith("= 4242")], [47, 52, 64])

    def test_exclusions(self):
        self.assertEqual({ln for _, _, ln, _ in self.rows}, set(range(12, 72)) - {21, 29, 65})
        self.assertEqual(self.rows[-2][-1], "unregister = 0")

    def test_drift(self):
        with self.assertRaises(ValueError):
            cfgmgr_results.bind(self.source.replace("CM_Get_Parent", "Other"), self.output)
        for output in (self.output[:-1], self.output[::-1], [*self.output[:-1], (77, "changed")]):
            with self.assertRaises(ValueError):
                cfgmgr_results.bind(self.source, output)
