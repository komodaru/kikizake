from pathlib import Path
import unittest

from catalog import Catalog
import fmt_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class FormatMessages(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "fmt")
        cls.output = windows.probe_output(ROOT, "fmt", "32")
        cls.rows = windows.reviewed_x86(ROOT, "fmt")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 32)
        for name, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))
            call = self.source.splitlines()[site - 1].strip()
            if name == "FormatMessageW":
                self.assertTrue(call.startswith("fw("))
            else:
                self.assertEqual(name, "FormatMessageA")
                self.assertTrue(call.startswith("fa(") or "FormatMessageA(" in call)
        self.assertEqual([r[1] for r in self.rows[23:27]], [79, 82, 84, 85])

    def test_capacity_and_errors(self):
        short, exact, terminated = [r[-1] for r in self.rows[19:22]]
        self.assertIn("cap 5: 0 err 122 [] next 23", short)
        self.assertIn("cap 11: 0 err 122 [] next 23", exact)
        self.assertIn("cap 12: 11 err 0 [hello world] next 00", terminated)
        self.assertEqual([int(r[-1].split()[-1]) for r in self.rows[27:]],
                         [57005, 317, 122, 15100, 87])

    def test_changed_recording(self):
        with self.assertRaises(ValueError):
            fmt_results.bind(self.source.replace("fa(", "fw("), self.output)
        for bad in [self.output[:-1], self.output[::-1], [(1, "fmt ")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                fmt_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
