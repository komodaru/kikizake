from pathlib import Path
import unittest

from catalog import Catalog
import shell_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class ShellPaths(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "shell")
        cls.output = windows.probe_output(ROOT, "shell", "32")
        cls.rows = windows.reviewed_x86(ROOT, "shell")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 170)
        self.assertEqual(len({r[0] for r in self.rows}), 15)
        for name, site, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))
            self.assertIn(name + "(", self.source.splitlines()[site - 1])

    def test_conditional_append(self):
        append = [ln for api, _, ln, _ in self.rows if api == "PathAppendA"]
        self.assertEqual(append, [98, 100, 102, 104, 106, 108, 110, 114, 116])
        self.assertIn(" + (null) -> ", self.output[110][1])
        self.assertTrue(self.output[111][1].startswith("append -> 0 "))
        self.assertEqual([name for name, _, ln, _ in self.rows if ln == 56],
                         ["PathFindFileNameA", "PathFindExtensionA", "PathIsRelativeA"])
        self.assertIn("ext [2e68696464656e]", self.output[55][1])

    def test_automation(self):
        variants = [t for name, _, _, t in self.rows if name == "VariantChangeTypeEx"]
        self.assertEqual(len(variants), 24)
        for t, expected in zip(variants[3:6], (2, 4, -2), strict=True):
            self.assertIn(f"[2 0 {expected}]", t)
        self.assertEqual(self.output[125][1], "bytelen len 2 bytes 5")
        self.assertIn("[3 80020005]", variants[15])
        self.assertIn("[3 0 16]", variants[16])
        self.assertIn("[3 8002000a]", variants[21])
        with self.assertRaises(ValueError):
            shell_results.bind(self.source, self.output[:-1] + [(151, "from vt 8 #23:")])

    def test_changed_recording(self):
        with self.assertRaises(ValueError):
            shell_results.bind(self.source.replace("PathAppendA(", "PathCombineA("), self.output)
        for bad in [self.output[:-1], self.output[::-1], [(1, "path ")] + self.output[1:]]:
            with self.assertRaises(ValueError):
                shell_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
