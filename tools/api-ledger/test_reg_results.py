"""Check direct results in the public reg-32 transcript."""

from pathlib import Path
import unittest

import reg_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class RegResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "reg")
        cls.output = windows.probe_output(ROOT, "reg", "32")
        cls.rows = reg_results.bind(cls.source, cls.output)

    def test_sites_and_exclusions(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "reg"), reg_results.SOURCE)
        self.assertEqual(len({row[0] for row in self.rows}), 16)
        excluded = {3, 5, 12, 39, 83, 87, 89, 91, 93, 95, 97, 104, 122, 124, 126, 134, 135, 140, 142, 147}
        self.assertEqual([row[2:] for row in self.rows], [row for row in self.output if row[0] not in excluded])
        for name, site, _, reply in self.rows:
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertNotIn("%WINDIR%", reply)
            self.assertNotIn("ULONG_PTR", reply)

    def test_ordered_deletes_and_queries(self):
        self.assertEqual([(site, number, text.split()[-1]) for name, site, number, text in self.rows
                          if name == "RegDeleteKeyA"],
                         [(111, 125, "5"), (113, 127, "0"), (114, 128, "2")])
        self.assertEqual([number for name, site, number, _ in self.rows
                          if name == "RegQueryValueExW" and site == 27], list(range(69, 79)))
        self.assertEqual([number for name, site, number, _ in self.rows
                          if name == "RegCreateKeyExA" and site == 84], [86, 88, 90, 92, 94])

    def test_reject_changes(self):
        changed = self.source.replace("RegDeleteTreeA(HKEY_CURRENT_USER, BASE));", "RegCloseKey(k));")
        with self.assertRaises(ValueError):
            reg_results.bind(changed, self.output)
        for number, other in [(5, 3), (69, 71), (127, 128), (144, 145)]:
            changed = self.output.copy()
            changed[number - 1] = number, self.output[other - 1][1]
            with self.subTest(number=number), self.assertRaises(ValueError):
                reg_results.bind(self.source, changed)
        for bad in (self.output[1:], self.output + self.output[:1], list(enumerate(text for _, text in self.output))):
            with self.assertRaises(ValueError):
                reg_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
