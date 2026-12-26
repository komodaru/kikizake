"""Bind only definite state-block answers on the recorded Windows device."""

from pathlib import Path
import unittest

from catalog import Catalog
import d3d9sb_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class D3d9sbResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "d3d9sb")
        cls.output = windows.probe_output(ROOT, "d3d9sb", "32")
        cls.rows = d3d9sb_results.bind(cls.source, cls.output)

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "d3d9sb"), d3d9sb_results.SOURCE)
        self.assertEqual(len(self.rows), 20)
        self.assertEqual(len({ln for _, _, ln, _ in self.rows}), 19)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for name, site, ln, text in self.rows:
            matches = catalog.resolve(name)
            self.assertEqual(len(matches), 1, name)
            keys.update(matches)
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, text))
        self.assertEqual(len(keys), 16)

    def test_success_evidence(self):
        lines = self.source.splitlines()
        self.assertIn("res[k] = get(i) == a ? '1' : '0'", lines[32])
        self.assertIn("DWORD v = 0;", lines[63])
        self.assertIn("get_npatch, 3, 4", lines[238])
        self.assertIn("return (DWORD)IDirect3DDevice9_GetNPatchMode(dev)", lines[152])
        for api, _, ln, text in self.rows:
            if ln <= 460:
                self.assertIn(" all 1 ", text)
                self.assertTrue(api.startswith("IDirect3DDevice9_Get"))
            self.assertNotIn("_Set", api)
        excluded = {373, 377, 382, 385, 387, 449, 454, 455, 456, 463, 464, 465, 469, 480, 482}
        self.assertTrue(excluded.isdisjoint({r[2] for r in self.rows}))
        self.assertEqual([site for _, site, n, _ in self.rows if n == 476], [64, 127])

    def test_reject_changed_initializers_and_predicate(self):
        for edited in (self.source.replace("BOOL b = 0;", "BOOL b = 1;"),
                       self.source.replace("get(i) == a", "get(i) != a"),
                       self.source.replace("get_vsf, 3, 4", "get_vsf, 0, 4")):
            with self.assertRaises(ValueError):
                d3d9sb_results.bind(edited, self.output)

    def test_reject_incomplete_and_wrong_replies(self):
        for changed in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                d3d9sb_results.bind(self.source, changed)
        for ln in {r[2] for r in self.rows}:
            changed = self.output.copy()
            changed[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                d3d9sb_results.bind(self.source, changed)
        for a, b in ((384, 385), (445, 446), (462, 463), (467, 469), (481, 482)):
            changed = self.output.copy()
            changed[a - 1] = a, self.output[b - 1][1]
            with self.subTest(line=a), self.assertRaises(ValueError):
                d3d9sb_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
