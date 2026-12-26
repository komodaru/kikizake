"""Check individual x86 size observations and the paired scrollbar calls."""

from pathlib import Path
import unittest

from catalog import Catalog
import sizes_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class SizesResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "sizes")
        cls.output = windows.probe_output(ROOT, "sizes", "32")
        cls.rows = sizes_results.bind(cls.source, cls.output)

    def test_catalog_and_sites(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "sizes"), sizes_results.SOURCE)
        self.assertEqual(len(self.rows), 73)
        self.assertEqual(len(set(self.rows)), 73)
        self.assertEqual(len({n for _, _, n, _ in self.rows}), 71)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for name, site, n, text in self.rows:
            matches = catalog.resolve(name)
            self.assertEqual(len(matches), 1, name)
            keys.update(matches)
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[n - 1], (n, text))
            label = "SetScrollPos" if n in (113, 114) else name
            self.assertEqual(text.split()[0].rstrip(":"), label)
        self.assertEqual(len(keys), 20)

    def test_individual_results(self):
        for name, _, n, text in self.rows:
            self.assertLess(n, 122)
            if name == "timeGetDevCaps":
                self.assertIn(": ret 0 beyond 0 min 1 ", text)
            elif name == "GlobalMemoryStatus":
                self.assertTrue(text.endswith("length 32 beyond 0"))
            elif name.startswith("GetStartupInfo"):
                self.assertTrue(text.endswith("cb 68 beyond 0"))
            elif n not in (102, 103, 111, 112, 113, 114):
                self.assertIn(": ret 1 ", text)

    def test_scroll_outputs(self):
        self.assertEqual(self.output[101:103], [
            (102, "SetScrollInfo vert: 30"), (103, "SetScrollInfo horz cbSize 0: 30 err 57005")])
        self.assertEqual(self.output[110:112], [
            (111, "GetScrollPos vert 30 horz 30"), (112, "GetScrollRange vert 0 100")])
        for n, site, result in [(113, 200, "50 -> 30 now 50"), (114, 203, "500 -> 50 now 91")]:
            text = "SetScrollPos vert " + result
            self.assertEqual([r for r in self.rows if r[2] == n], [
                ("SetScrollPos", site, n, text), ("GetScrollPos", site + 1, n, text)])

    def test_reject_changed_recording(self):
        altered = self.output.copy()
        altered[112] = (113, self.output[113][1])
        for output in [altered, self.output[:-1], self.output[::-1], [(2, self.output[0][1])] + self.output[1:]]:
            with self.assertRaises(ValueError):
                sizes_results.bind(self.source, output)
        with self.assertRaises(ValueError):
            sizes_results.bind(self.source.replace("SB_VERT", "SB_HORZ"), self.output)


if __name__ == "__main__":
    unittest.main()
