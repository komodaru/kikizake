import unittest
from collections import Counter
from pathlib import Path

import res_results


ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "golden/probes/res-32"


class ResourceResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "probes/src/res.c").read_text(encoding="utf-8")
        cls.output = list(enumerate((GOLDEN / "stdout.txt").read_text(encoding="utf-8").splitlines(), 1))

    def test_record(self):
        self.assertEqual((GOLDEN / "src").read_text().strip(), res_results.RECORD_SOURCE)
        self.assertEqual((GOLDEN / "exit").read_text().strip(), "0")
        rows = res_results.bind(self.source, self.output)
        self.assertEqual(len(rows), len(set(rows)))
        for name, site, ln, reply in rows:
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, reply), self.output[ln - 1])
        self.assertEqual({ln for _, _, ln, _ in rows},
                         {1, 2, 24, 35, 44, 57, 60, 72, 74, 76, 80, 82, 83, 84, 86, 89, 90, 92, 99})
        self.assertEqual({(name, ln) for name, _, ln, _ in rows if name.startswith("FindResource")},
                         {("FindResourceA", 24), ("FindResourceExA", 35)})

    def test_catalog(self):
        names = {name for name, *_ in res_results.bind(self.source, self.output)}
        self.assertEqual(len(names), 25)
        with (ROOT / "target/win32.tsv").open(encoding="utf-8") as catalog:
            functions = Counter(fields[4] for fields in (line.split("\t") for line in catalog)
                                if fields[1] == "function" and fields[4] in names)
        self.assertEqual(functions, Counter(names))

    def test_reject_changed_evidence(self):
        for ln, expected, *_ in res_results.REPLIES:
            with self.subTest(line=ln), self.assertRaises(ValueError):
                output = self.output.copy()
                output[ln - 1] = (ln, expected + " extra")
                res_results.bind(self.source, output)
        for ln, other in [(24, 31), (35, 34), (74, 75), (72, 85), (3, 2), (90, 92)]:
            with self.subTest(line=ln, other=other), self.assertRaises(ValueError):
                output = self.output.copy()
                output[ln - 1] = (ln, output[other - 1][1])
                res_results.bind(self.source, output)
        with self.assertRaises(ValueError):
            res_results.bind(self.source, self.output[:-1])
        with self.assertRaises(ValueError):
            res_results.bind(self.source.replace("lang == 0xffff", "lang != 0xffff"), self.output)
        with self.assertRaises(ValueError):
            res_results.bind(self.source.replace("E(DestroyMenu(m));", "BOOL DestroyMenu(HMENU);"), self.output)
