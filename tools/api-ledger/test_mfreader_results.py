"""Check explicit success predicates on the published audio reader inputs."""

from pathlib import Path
import unittest

from catalog import Catalog
import mfreader_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MfreaderResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mfreader")
        cls.output = windows.probe_output(ROOT, "mfreader", "32")
        cls.rows = mfreader_results.bind(cls.source, cls.output)

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mfreader"), mfreader_results.SOURCE)
        self.assertEqual(len(self.rows), 19)
        self.assertEqual(len({ln for _, _, ln, _ in self.rows}), 15)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for api, site, ln, text in self.rows:
            matches = catalog.resolve(api)
            self.assertEqual(len(matches), 1, api)
            keys.update(matches)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])
        self.assertEqual(len(keys), 5)

    def test_successful_branches(self):
        self.assertEqual([site for _, site, n, _ in self.rows if n == 3], [104, 105])
        self.assertEqual([n for _, site, n, _ in self.rows if site == 51], [24, 61])
        self.assertEqual([n for _, site, n, _ in self.rows if site == 70], [11, 30, 49, 67])
        self.assertEqual([n for _, site, n, _ in self.rows if site == 307], [58])
        self.assertNotIn("IMFSourceReader_GetStreamSelection", {r[0] for r in self.rows})

    def test_reject_edited_expression_or_answer(self):
        with self.assertRaises(ValueError):
            mfreader_results.bind(self.source.replace("hr |=", "hr ="), self.output)
        for altered in (self.output[::-1], self.output[:-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                mfreader_results.bind(self.source, altered)
        for ln in {row[2] for row in self.rows}:
            changed = self.output.copy()
            changed[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                mfreader_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
