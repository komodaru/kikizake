"""Review x86 rectangle operations, live windows and fixed message filters."""

from pathlib import Path
import unittest

from catalog import Catalog
import user_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class UserResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "user")
        cls.output = windows.probe_output(ROOT, "user", "32")
        cls.rows = user_results.bind(cls.source, cls.output)
        cls.sites = {ln: (name, site) for name, site, ln, _ in cls.rows}

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "user"), user_results.SOURCE)
        self.assertEqual(len(self.rows), 65)
        self.assertEqual(len(self.sites), len(self.rows))
        self.assertEqual(len({name for name, *_ in self.rows}), 27)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        for name, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1, name)
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])

    def test_rectangles(self):
        self.assertTrue(set(range(1, 30)) <= self.sites.keys())
        self.assertEqual(self.sites[5], ("IntersectRect", 25))
        self.assertEqual(self.sites[11], ("SubtractRect", 32))
        self.assertEqual(self.sites[18], ("IsRectEmpty", 37))
        self.assertEqual(self.sites[24], ("PtInRect", 40))
        self.assertEqual(self.sites[28], self.sites[29])

    def test_window_lifetime(self):
        self.assertEqual(self.sites[61], ("CreateWindowExA", 175))
        self.assertEqual(self.sites[73], ("IsWindow", 191))
        self.assertEqual(self.sites[100], ("GetWindowTextA", 214))
        self.assertEqual(self.sites[107], ("PeekMessageA", 226))
        self.assertEqual(self.sites[116], ("GetMessageA", 234))
        self.assertEqual(self.sites[147], ("DestroyWindow", 261))
        self.assertEqual(self.sites[150], ("UnregisterClassA", 265))
        for ln in (53, 54, 55, 62, 74, 80, 81, 108, 148, 149, 151):
            self.assertNotIn(ln, self.sites)
        self.assertTrue(set(range(117, 138)).isdisjoint(self.sites))

    def test_reject_wrong_expression_or_reply(self):
        with self.assertRaises(ValueError):
            user_results.bind(self.source.replace("E(h != NULL);", "E(h == NULL);"), self.output)
        for altered in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                user_results.bind(self.source, altered)
        for a, b in ((16, 17), (52, 53), (98, 100), (103, 112), (113, 115), (142, 143)):
            altered = self.output.copy()
            altered[a - 1] = a, self.output[b - 1][1]
            with self.subTest(line=a), self.assertRaises(ValueError):
                user_results.bind(self.source, altered)

    def test_whole_line(self):
        for _, _, ln, text in self.rows:
            altered = self.output.copy()
            altered[ln - 1] = ln, text + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                user_results.bind(self.source, altered)


if __name__ == "__main__":
    unittest.main()
