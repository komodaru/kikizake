from pathlib import Path
import unittest

from catalog import Catalog
import versions_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class VersionsResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "versions")
        cls.output = windows.probe_output(ROOT, "versions", "32")
        cls.rows = versions_results.bind(cls.source, cls.output)

    def test_record_and_sites(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "versions"), versions_results.SOURCE)
        self.assertEqual(len(self.rows), 234)
        self.assertEqual({ln for _, _, ln, _ in self.rows},
                         set(range(1, 109)) | set(range(1354, 1359)) | set(range(2604, 2611)))
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len({r[0] for r in self.rows}), 6)
        for api, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(api)), 1)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])

    def test_ansi_wide_and_false_arm(self):
        self.assertEqual([r[1] for r in self.rows[:216]], [52, 53] * 108)
        self.assertEqual([ln for api, _, ln, _ in self.rows if api == "GetLastError"], [1354, 1358, 2604, 2608])
        self.assertEqual([site for api, site, _, _ in self.rows if api.startswith("VerifyVersionInfo")],
                         [37] * 5 + [25] * 5)
        self.assertEqual([site for _, site, _, _ in self.rows[-4:]], [144, 146, 145, 147])

    def test_reject_changed_arms(self):
        with self.assertRaises(ValueError):
            versions_results.bind(self.source.replace("if (wide)", "if (!wide)"), self.output)
        for changed in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                versions_results.bind(self.source, changed)
        for a, b in ((1, 2), (108, 107), (1354, 2604), (2605, 2606), (2609, 2610)):
            changed = self.output.copy()
            changed[a - 1] = a, self.output[b - 1][1]
            with self.assertRaises(ValueError):
                versions_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
