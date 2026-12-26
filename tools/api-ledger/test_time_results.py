"""Check the x86 time-probe sites and both halves of conversion pairs."""

from pathlib import Path
import unittest

from catalog import Catalog
import time_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class TimeResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "time")
        cls.output = windows.probe_output(ROOT, "time", "32")
        cls.rows = windows.reviewed_x86(ROOT, "time")

    def test_catalog(self):
        self.assertEqual(len(self.rows), 58)
        self.assertEqual(len({ln for _, _, ln, _ in self.rows}), 46)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for name, site, ln, text in self.rows:
            matches = catalog.resolve(name)
            self.assertEqual(len(matches), 1, name)
            keys.update(matches)
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, text))
        self.assertEqual(len(keys), 9)

    def test_success_and_pairs(self):
        for name, site, ln, text in self.rows:
            if site in (18, 32):
                self.assertIn(": 1 err 0", text)
            elif site in (39, 41, 61, 65):
                self.assertIn(": 1 ", text)
                self.assertIn(" back 1 ", text)
                self.assertEqual(sum(row[2] == ln for row in self.rows), 2)
            elif name == "CompareFileTime":
                self.assertIn("= " + ("-1", "1", "0", "-1")[ln - 52] + " err ", text)
            elif site in (131, 143):
                count, data = text.rsplit(" -> ", 1)[1].split()
                self.assertEqual(len(bytes.fromhex(data[1:-1])) + 1, int(count))
            else:
                self.assertRegex(text, r"= [1-9][0-9]* err 0$")

    def test_reject_changed_records(self):
        for changed in (self.output[:-1], self.output[::-1], [(1, "")] + self.output[1:]):
            with self.assertRaises(ValueError):
                time_results.bind(self.source, changed)
        with self.assertRaises(ValueError):
            time_results.bind(self.source.replace("CompareFileTime(", "Other("), self.output)
