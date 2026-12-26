from pathlib import Path
import unittest

from catalog import Catalog
import windows
import wicmeta_results as meta


ROOT = Path(__file__).resolve().parents[2]


class WicMetadataResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "wicmeta")
        cls.output = windows.probe_output(ROOT, "wicmeta", "32")
        cls.rows = meta.bind(cls.source, cls.output)

    def test_identity(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "wicmeta"), meta.SOURCE)
        self.assertEqual([(n, reply) for _, _, n, reply in self.rows], self.output)
        self.assertEqual(len(self.rows), 56)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        ids = set()
        for api, site, *_ in self.rows:
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual(len(catalog.resolve(api)), 1)
            ids.update(catalog.resolve(api))
        self.assertEqual(len(ids), 7)

    def test_query_sites(self):
        self.assertEqual([n for name, _, n, _ in self.rows if name == "IEnumString_Next"], [28, 29, 30, 31])
        self.assertEqual([site for _, site, _, _ in self.rows if site in (44, 52)], [44, 52] * 16)
        self.assertEqual(self.rows[47], ("IWICBitmapFrameDecode_GetMetadataQueryReader", 59, 48,
                                        "bmp24: GetMetadataQueryReader 0x88982f81 null"))

    def test_reject_changed_query(self):
        with self.assertRaises(ValueError):
            meta.bind(self.source.replace("r, name, NULL", "r, name, &v"), self.output)
        for n, reply in self.output:
            changed = self.output.copy()
            changed[n - 1] = (n, reply + " extra")
            with self.subTest(line=n), self.assertRaises(ValueError):
                meta.bind(self.source, changed)
        for changed in (self.output[:-1], self.output + self.output[-1:], self.output[::-1]):
            with self.assertRaises(ValueError):
                meta.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
