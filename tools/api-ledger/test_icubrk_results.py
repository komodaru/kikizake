"""Verify x86 ICU evidence against the reviewed call sites and recording."""

from pathlib import Path
import unittest

from catalog import Catalog
import icubrk_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class IcuBreakResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "icubrk")
        cls.output = windows.probe_output(ROOT, "icubrk", "32")
        cls.rows = icubrk_results.bind(cls.source, cls.output)

    def test_catalog_and_transcript(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "icubrk"), icubrk_results.SOURCE)
        self.assertEqual(len(self.rows), 124)
        self.assertEqual(len(set(self.rows)), len(self.rows))
        self.assertEqual({n for _, _, n, _ in self.rows}, {*range(3, 48), 50})
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        for name, site, n, text in self.rows:
            self.assertEqual(catalog.resolve(name), {("Windows.Win32.Globalization", "Apis", name)})
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual((n, text), self.output[n - 1])
        self.assertEqual(len({name for name, *_ in self.rows}), 13)

    def test_printed_boundaries(self):
        for n in (*range(3, 36), 42, 45, 47):
            status, first, *rest = map(int, self.output[n - 1][1].split(": ")[1].split())
            self.assertLessEqual(status, 0)
            self.assertEqual(first, 0)
            self.assertEqual([first, *rest], sorted({first, *rest}))
            setter = {42: "ubrk_setUText", 45: "ubrk_setUText", 47: "ubrk_setText"}.get(n, "ubrk_open")
            expected = {setter, "ubrk_current"}
            if rest:
                expected.add("ubrk_next")
            self.assertEqual({name for name, _, ln, _ in self.rows if ln == n}, expected)
        self.assertIn(("ubrk_next", 151, 50, "open without text: 1 status 0 current 0 next -1"), self.rows)

    def test_stack_and_allocated_text(self):
        expected = {120: "same 1", 125: "same 1", 128: "allocated 1", 133: "close: 1"}
        self.assertEqual({site for name, site, _, _ in self.rows if name.startswith("utext_")}, set(expected))
        for _, site, _, text in self.rows:
            if site in expected:
                self.assertTrue(text.endswith(expected[site]))

    def test_changed_source_and_output(self):
        changed = self.output.copy()
        changed[41] = (42, self.output[44][1])
        for output in [changed, self.output[:-1], self.output[::-1], [(2, self.output[0][1])] + self.output[1:]]:
            with self.assertRaises(ValueError):
                icubrk_results.bind(self.source, output)
        with self.assertRaises(ValueError):
            icubrk_results.bind(self.source.replace("ubrk_first(b)", "ubrk_last(b)"), self.output)


if __name__ == "__main__":
    unittest.main()
