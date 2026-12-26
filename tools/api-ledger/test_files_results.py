from pathlib import Path
import unittest

from catalog import Catalog
import windows
import files_results as files


ROOT = Path(__file__).resolve().parents[2]


class FileResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "files")
        cls.output = windows.probe_output(ROOT, "files", "32")
        cls.rows = windows.reviewed_x86(ROOT, "files")

    def test_bindings(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 44)
        self.assertEqual(len({row[0] for row in self.rows}), 16)
        for api, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(api)), 1, api)
            self.assertTrue(self.source.splitlines()[site - 1].strip().startswith("E("))
            self.assertEqual((ln, text), self.output[ln - 1])

    def test_expressions(self):
        self.assertEqual([row[1] for row in self.rows[:2]], [55, 56])
        self.assertTrue(self.rows[0][-1].endswith("= 1 err 57005"))
        self.assertTrue(self.rows[1][-1].endswith("= 0 err 183"))
        cf2 = [text for name, _, _, text in self.rows if name == "CreateFile2"]
        self.assertEqual([text.split()[-1] for text in cf2], ["2", "80", "32"])
        self.assertFalse(any("GetFullPathName" in r[-1] for r in self.rows))

    def test_reject_changes(self):
        with self.assertRaises(ValueError):
            files.bind(self.source.replace("CopyFileA(", "other("), self.output)
        for changed in [self.output[::-1], self.output[:-1], [(1, "")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                files.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
