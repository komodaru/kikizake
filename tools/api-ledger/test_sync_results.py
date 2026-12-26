"""Check bindings against the published probe and the Win32 inventory."""

from collections import Counter
from pathlib import Path
import unittest

import sync_results


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


class SyncResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        probe = ROOT / "golden/probes/sync-32"
        cls.source = (ROOT / "probes/src/sync.c").read_text(encoding="utf-8")
        cls.output = list(enumerate((probe / "stdout.txt").read_text(encoding="utf-8").splitlines(), 1))
        cls.rows = sync_results.bind(cls.source, cls.output)
        cls.by_line = {row[2]: row[:2] for row in cls.rows}

    def test_published_run(self):
        probe = ROOT / "golden/probes/sync-32"
        self.assertEqual((probe / "src").read_text().strip(), sync_results.SOURCE)
        self.assertEqual((probe / "exit").read_text().strip(), "0")
        self.assertEqual(len(self.rows), 73)
        self.assertEqual(len(self.by_line), len(self.rows))
        for _, _, number, text in self.rows:
            self.assertEqual(self.output[number - 1], (number, text))

    def test_catalog(self):
        api = {name for name, *_ in self.rows}
        self.assertEqual(len(api), 26)
        counts = Counter()
        with (ROOT / "target/win32.tsv").open(encoding="utf-8") as inventory:
            for line in inventory:
                fields = line.rstrip("\n").split("\t")
                if fields[1] == "function" and fields[4] in api:
                    counts[fields[4]] += 1
        self.assertEqual(counts, Counter(api))

    def test_attribution(self):
        self.assertEqual(self.by_line[31], ("WaitForSingleObject", 63))
        self.assertEqual(self.by_line[44], ("WaitForSingleObject", 80))
        self.assertEqual(self.by_line[45], ("WaitForSingleObject", 80))
        self.assertEqual(self.by_line[50], ("GetLastError", 87))
        self.assertEqual(self.by_line[51], ("CreateEventA", 88))
        self.assertEqual(self.by_line[58], ("CreateMutexA", 97))
        self.assertEqual(self.by_line[70], ("DuplicateHandle", 113))
        self.assertEqual(self.by_line[106], ("TlsAlloc", 166))
        self.assertEqual(self.by_line[119], ("ResumeThread", 182))
        self.assertEqual(self.by_line[128], ("GetThreadPriority", 192))
        excluded = {19, 29, 40, 46, 47, 54, 56, 65, 69, 92, 95, 96, 108, 109, 111, 131, 133, 134, 137}
        self.assertTrue(excluded.isdisjoint(self.by_line))

    def test_reject_other_source(self):
        with self.assertRaises(ValueError):
            sync_results.bind(self.source.replace("E(SetEvent(ea));", "void SetEvent(void);"), self.output)

    def test_reject_incomplete_or_ambiguous_output(self):
        for changed in (self.output[:-1], self.output + self.output[:1], self.output[::-1]):
            with self.assertRaises(ValueError):
                sync_results.bind(self.source, changed)

    def test_exact_replies(self):
        for _, _, ln, text in self.rows:
            with self.subTest(line=ln), self.assertRaises(ValueError):
                changed = self.output.copy()
                changed[ln - 1] = (ln, text + " extra")
                sync_results.bind(self.source, changed)
        for dest, other in ((3, 4), (28, 29), (53, 54), (118, 119)):
            with self.subTest(line=dest), self.assertRaises(ValueError):
                changed = self.output.copy()
                changed[dest - 1] = (dest, self.output[other - 1][1])
                sync_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
