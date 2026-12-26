from pathlib import Path
import unittest

from catalog import Catalog
import windows
import pipes_results as pipes


ROOT = Path(__file__).resolve().parents[2]


class PipeResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "pipes")
        cls.output = windows.probe_output(ROOT, "pipes", "32")
        cls.rows = windows.reviewed_x86(ROOT, "pipes")

    def test_bindings(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 110)
        self.assertEqual(len({row[0] for row in self.rows}), 19)
        for api, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(api)), 1, api)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])
            self.assertNotIn(ln, {20, 21, 26, 61, 100})

    def test_modes(self):
        rows = {ln: (api, text) for api, _, ln, text in self.rows}
        self.assertEqual(len(rows), len(self.rows))
        for ln, api, result in [
            (3, "PeekNamedPipe", "read 3 avail 3"),
            (13, "ReadFile", "err 109 got 0"),
            (18, "WriteFile", "err 232 wrote 0"),
            (71, "ReadFile", "err 234"),
            (108, "ConnectNamedPipe", "err 997"),
            (118, "CancelIo", "= 1"),
            (119, "GetOverlappedResult", "err 995"),
        ]:
            self.assertEqual(rows[ln][0], api)
            self.assertIn(result, rows[ln][1])

    def test_reject_changes(self):
        with self.assertRaises(ValueError):
            pipes.bind(self.source.replace("PeekNamedPipe(", "other("), self.output)
        for changed in [self.output[::-1], self.output[:-1], [(1, "")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                pipes.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
