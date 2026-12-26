"""Check successful fixed x86 Media Foundation replies."""

from pathlib import Path
import unittest

from catalog import Catalog
import mfvideo_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MfvideoResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mfvideo")
        cls.output = windows.probe_output(ROOT, "mfvideo", "32")
        cls.rows = mfvideo_results.bind(cls.source, cls.output)

    def test_sites_and_inherited_methods(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mfvideo"), mfvideo_results.SOURCE)
        self.assertEqual(len(self.rows), 76)
        self.assertEqual(len({ln for _, _, ln, _ in self.rows}), 33)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        resolved = set()
        for name, site, ln, text in self.rows:
            keys = catalog.resolve(name)
            self.assertEqual(len(keys), 1, name)
            resolved.update(keys)
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual((ln, text), self.output[ln - 1])
        self.assertEqual(len(resolved), 32)
        self.assertEqual(catalog.resolve("IMFPresentationDescriptor_GetUINT64"),
                         catalog.resolve("IMFMediaType_GetUINT64"))

    def test_direct_results(self):
        def sites(number):
            return {site for _, site, ln, _ in self.rows if ln == number}

        for ln in range(1, 11):
            self.assertEqual(sites(ln), {36, 43})
        self.assertEqual(sites(16), {120, 121})
        self.assertEqual(sites(19), {127, 103, 105})
        self.assertEqual(sites(20), {132, 103})
        self.assertEqual(sites(24), {263})
        self.assertEqual(sites(26), {280, 286, 287})
        for ln in (27, 30):
            self.assertNotIn(160, sites(ln))
        for ln in (32, 40):
            self.assertIn(160, sites(ln))
        for ln in (11, 14, 17, 21, 33, 34, 36, 37, 42, 43):
            self.assertFalse(sites(ln))

    def test_reject_changed_control_flow(self):
        with self.assertRaises(ValueError):
            mfvideo_results.bind(self.source.replace("if (res) hr =", "if (!res) hr ="), self.output)
        for changed in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                mfvideo_results.bind(self.source, changed)

    def test_whole_reply_and_order(self):
        for ln in {ln for _, _, ln, _ in self.rows}:
            altered = self.output.copy()
            altered[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                mfvideo_results.bind(self.source, altered)
        for a, b in ((1, 2), (19, 20), (27, 30), (32, 40)):
            altered = self.output.copy()
            altered[a - 1] = a, self.output[b - 1][1]
            with self.subTest(line=a), self.assertRaises(ValueError):
                mfvideo_results.bind(self.source, altered)


if __name__ == "__main__":
    unittest.main()
