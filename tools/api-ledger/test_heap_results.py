"""Run against the published probe and the generated Win32 catalog."""

from pathlib import Path
import unittest

import heap_results


ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "golden/probes/heap-32"


class HeapResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "probes/src/heap.c").read_text(encoding="utf-8")
        stdout = (GOLDEN / "stdout.txt").read_text(encoding="utf-8")
        cls.output = list(enumerate(stdout.splitlines(), 1))
        cls.rows = heap_results.bind(cls.source, cls.output)

    def test_receipt_and_catalog(self):
        self.assertEqual((GOLDEN / "src").read_text().strip(), heap_results.SOURCE)
        self.assertEqual((GOLDEN / "exit").read_text().strip(), "0")
        names = {r[0] for r in self.rows}
        self.assertEqual(len(names), 21)
        catalog = {name: [] for name in names}
        with (ROOT / "target/win32.tsv").open(encoding="utf-8") as stream:
            for line in stream:
                fields = line.rstrip("\n").split("\t")
                if fields[1] == "function" and fields[4] in names:
                    catalog[fields[4]].append(fields[5:])
        for name, matches in catalog.items():
            self.assertEqual(matches, [["KERNEL32.dll", name]])

    def test_actual_expressions(self):
        self.assertEqual(len(self.rows), 84)
        self.assertEqual(len(set(self.rows)), len(self.rows))
        for name, site, ln, text in self.rows:
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])
        sites = {(name, site, ln) for name, site, ln, _ in self.rows}
        self.assertIn(("HeapAlloc", 31, 43), sites)
        self.assertIn(("GlobalUnlock", 45, 51), sites)
        self.assertIn(("VirtualFree", 83, 76), sites)
        self.assertIn(("GlobalFlags", 40, 47), sites)
        self.assertIn(("GlobalFlags", 42, 48), sites)
        for name, site in (("HeapReAlloc", 17), ("HeapSize", 18)):
            self.assertEqual([ln for n, s, ln, _ in self.rows if (n, s) == (name, site)],
                             [2, 6, 22, 26, 30, 34, 38])

    def test_exclusions(self):
        excluded = set(range(1, 41, 4)) | {
            10, 14, 18, 42, 44, 52, 64, 66, 67, 75, 77, 78, 79, 80, 81, 82,
            84, 85, 87, 89, 91, 92, 97, 100, 104,
        }
        self.assertTrue(excluded.isdisjoint(ln for _, _, ln, _ in self.rows))
        self.assertTrue({"HeapCreate", "GetProcessHeap", "LocalUnlock", "GetSystemInfo"}
                        .isdisjoint(name for name, *_ in self.rows))

    def test_reject_incomplete_and_changed_replies(self):
        for bad in (self.output[:-1], self.output + [self.output[-1]],
                    self.output[:1] + self.output[:1] + self.output[2:]):
            with self.assertRaises(ValueError):
                heap_results.bind(self.source, bad)
        for ln in {n for _, _, n, _ in self.rows} | {10, 14, 18}:
            bad = self.output.copy()
            bad[ln - 1] = (ln, bad[ln - 1][1] + " ")
            with self.assertRaises(ValueError, msg=f"line {ln}"):
                heap_results.bind(self.source, bad)
        for dst, src in ((51, 52), (52, 51), (76, 77), (77, 76), (85, 46),
                         (47, 48), (2, 10), (43, 44)):
            bad = self.output.copy()
            bad[dst - 1] = (dst, bad[src - 1][1])
            with self.assertRaises(ValueError):
                heap_results.bind(self.source, bad)

    def test_reject_changed_control_flow(self):
        changed = self.source.replace("E(HeapDestroy(h));", "if (0) E(HeapDestroy(h));")
        with self.assertRaises(ValueError):
            heap_results.bind(changed, self.output)


if __name__ == "__main__":
    unittest.main()
