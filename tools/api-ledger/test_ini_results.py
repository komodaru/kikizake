"""Check the x86 profile API replies without crediting file dumps."""

from pathlib import Path
import unittest

import ini_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class IniResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "ini")
        cls.output = windows.probe_output(ROOT, "ini", "32")
        cls.rows = ini_results.bind(cls.source, cls.output)

    def test_sites_and_exclusions(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "ini"), ini_results.SOURCE)
        self.assertEqual(len({row[0] for row in self.rows}), 8)
        numbers = (*range(1, 58), 81, 82, 87, 91, 94)
        self.assertEqual([row[2:] for row in self.rows], [self.output[n - 1] for n in numbers])
        for name, site, _, reply in self.rows:
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertNotIn("wr-ini", reply)

    def test_query_variants(self):
        self.assertEqual([site for name, site, _, _ in self.rows if name == "GetPrivateProfileStringA"],
                         [38] * 30 + [158])
        self.assertEqual([(site, number) for name, site, number, _ in self.rows if name == "GetPrivateProfileStructA"],
                         [(133, 43), (134, 44), (135, 45)])
        self.assertEqual(self.rows[-1][:3], ("GetPrivateProfileIntA", 167, 94))
        self.assertTrue(self.rows[-1][3].endswith("4294967293 err 2"))

    def test_reject_changes(self):
        changed = self.source.replace("GetPrivateProfileStringA(sec, key, def, b, cap, path)", "0")
        with self.assertRaises(ValueError):
            ini_results.bind(changed, self.output)
        for number, other in [(14, 15), (21, 22), (39, 40), (43, 44), (87, 91)]:
            changed = self.output.copy()
            changed[number - 1] = number, self.output[other - 1][1]
            with self.subTest(number=number), self.assertRaises(ValueError):
                ini_results.bind(self.source, changed)
        for bad in (self.output[1:], self.output + self.output[:1], list(enumerate(text for _, text in self.output))):
            with self.assertRaises(ValueError):
                ini_results.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
