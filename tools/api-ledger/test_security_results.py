"""Only the fixed well-known SID and local descriptor cases are bound."""

from pathlib import Path
import unittest

from catalog import Catalog
import security_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class SecurityResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "security")
        cls.output = windows.probe_output(ROOT, "security", "32")
        cls.rows = security_results.bind(cls.source, cls.output)
        cls.sites = {}
        for name, site, ln, _ in cls.rows:
            cls.sites.setdefault(ln, set()).add((name, site))

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "security"), security_results.SOURCE)
        self.assertEqual(len(self.rows), 69)
        self.assertEqual(len(self.sites), 46)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for name, site, ln, text in self.rows:
            matches = catalog.resolve(name)
            self.assertEqual(len(matches), 1, name)
            keys.update(matches)
            self.assertEqual((ln, text), self.output[ln - 1])
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
        self.assertEqual(len(keys), 20)

    def test_local_structures_only(self):
        self.assertTrue(set(self.sites) <= set(range(5, 49)) | set(range(76, 85)))
        self.assertTrue({6, 11, 13, 14, 37, 40, 41}.isdisjoint(self.sites))
        self.assertEqual(self.sites[8], {("EqualSid", 50)})
        self.assertEqual(self.sites[10], {("EqualSid", 53)})
        self.assertEqual(self.sites[29], {("GetAclInformation", 17), ("GetAclInformation", 18),
                                         ("IsValidAcl", 19)})
        self.assertEqual(self.sites[39], {("AddAccessAllowedAce", 82)})
        self.assertEqual(self.sites[48], {("GetAce", 22), ("GetLengthSid", 24)})
        self.assertEqual(self.sites[84], {("GetSecurityDescriptorLength", 159)})

    def test_reject_changed_sequence(self):
        with self.assertRaises(ValueError):
            security_results.bind(self.source.replace("BYTE small[40]", "BYTE small[64]"), self.output)
        for changed in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                security_results.bind(self.source, changed)
        for a, b in ((8, 10), (15, 14), (25, 26), (31, 32), (39, 40), (47, 48)):
            changed = self.output.copy()
            changed[a - 1] = a, self.output[b - 1][1]
            with self.subTest(line=a), self.assertRaises(ValueError):
                security_results.bind(self.source, changed)

    def test_whole_lines(self):
        for ln in self.sites:
            changed = self.output.copy()
            changed[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                security_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
