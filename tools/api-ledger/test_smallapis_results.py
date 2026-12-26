from pathlib import Path
import unittest

from catalog import Catalog
import smallapis_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class SmallApisResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "smallapis")
        cls.output = windows.probe_output(ROOT, "smallapis", "32")
        cls.rows = smallapis_results.bind(cls.source, cls.output)

    def test_record_and_sites(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "smallapis"), smallapis_results.SOURCE)
        self.assertEqual(len(self.rows), 32)
        self.assertEqual({ln for _, _, ln, _ in self.rows}, set(range(1, 17)) | set(range(25, 36)))
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len({r[0] for r in self.rows}), 8)
        for api, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(api)), 1)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])

    def test_search_and_error_sites(self):
        self.assertEqual([r[1] for r in self.rows[:16]], [17, 22] * 8)
        self.assertEqual([ln for api, _, ln, _ in self.rows if api == "GetLastError"], [26, 27, 28, 29, 31])
        self.assertEqual([site for api, site, _, _ in self.rows if api == "CoInitializeSecurity"], [82, 84, 85])

    def test_reject_wrong_site_or_reply(self):
        with self.assertRaises(ValueError):
            smallapis_results.bind(self.source.replace("CoInitialize(NULL);", ""), self.output)
        for changed in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                smallapis_results.bind(self.source, changed)
        for a, b in ((1, 2), (3, 5), (27, 28), (33, 34)):
            changed = self.output.copy()
            changed[a - 1] = a, self.output[b - 1][1]
            with self.assertRaises(ValueError):
                smallapis_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
