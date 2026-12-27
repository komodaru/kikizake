import unittest
from collections import Counter
from pathlib import Path

import catalog
import tci_results
import windows

ROOT = Path(__file__).resolve().parents[2]


class CharsetInfo(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "tci")
        cls.out = list(windows.probe_output(ROOT, "tci", "32"))
        cls.rows = windows.reviewed_x86(ROOT, "tci")

    def test_calls_and_results(self):
        self.assertEqual(self.rows, tci_results.bind(self.source, self.out))
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            cat = catalog.Catalog(stream)
        (key,) = cat.resolve("TranslateCharsetInfo")
        self.assertEqual(key[1:], ("Apis", "TranslateCharsetInfo"))
        self.assertEqual(Counter(r[1] for r in self.rows), {22: 16, 27: 17, 33: 17, 43: 16})
        calls = windows.probe_calls(ROOT, "tci")
        self.assertEqual({site for _, site, _ in tci_results._GROUPS}, set(calls["TranslateCharsetInfo"]))
        for name, site, n, text in self.rows:
            self.assertEqual(name, "TranslateCharsetInfo")
            self.assertIn(site, calls[name])
            self.assertEqual(self.out[n - 1], (n, text))
        failures = {n for n, t in self.out if t.endswith(" = 0")}
        self.assertEqual(len(failures), 21)
        self.assertEqual({r[2] for r in self.rows}, set(range(1, 88)) - failures)

    def test_signature_round_trip(self):
        by_cp = {}
        for _, site, _, text in self.rows:
            fields = text.split(" = 1 ")[1].split()
            if site == 27:
                by_cp[fields[3]] = fields
        self.assertEqual(len(by_cp), 17)
        for _, site, n, text in self.rows:
            if site not in (22, 33):
                continue
            fields = text.split(" = 1 ")[1].split()
            self.assertEqual(fields, by_cp[fields[3]])
            if site == 33:
                self.assertEqual(int(fields[-2], 16), 1 << (n - 38))
                self.assertEqual(fields[-1], "0")

    def test_reject_changes(self):
        with self.assertRaises(ValueError):
            tci_results.bind(self.source.replace("TCI_SRCFONTSIG", "TCI_SRCCHARSET"), self.out)
        for i, (n, text) in enumerate(self.out):
            for changed in ([], [(n + 1, text)], [(n, text.split(" = ")[0] + " = 0"
                                                    if " = 1 " in text else self.out[0][1])]):
                with self.assertRaises(ValueError):
                    tci_results.bind(self.source, self.out[:i] + changed + self.out[i + 1:])
        with self.assertRaises(ValueError):
            tci_results.bind(self.source, self.out + self.out[-1:])
