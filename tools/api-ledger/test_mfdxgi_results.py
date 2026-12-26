"""Check surface, reader and allocator replies in the recorded x86 MF probe."""

from pathlib import Path
import unittest

from catalog import Catalog
import mfdxgi_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MfdxgiResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mfdxgi")
        cls.output = windows.probe_output(ROOT, "mfdxgi", "32")
        cls.rows = mfdxgi_results.bind(cls.source, cls.output)
        cls.sites = {}
        for api, site, ln, _ in cls.rows:
            cls.sites.setdefault(ln, set()).add((api, site))

    def test_record_and_calls(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mfdxgi"), mfdxgi_results.SOURCE)
        self.assertEqual(len(self.rows), 59)
        self.assertEqual(len(self.sites), 56)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        resolved = set()
        for api, site, ln, text in self.rows:
            keys = catalog.resolve(api)
            self.assertEqual(len(keys), 1, api)
            resolved.update(keys)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, text))
        self.assertEqual(len(resolved), 31)

    def test_unambiguous_results(self):
        self.assertEqual(self.sites[5], {("IMFMediaBuffer_GetMaxLength", 66)})
        self.assertEqual(self.sites[6], {("IMFMediaBuffer_QueryInterface", 71)})
        self.assertEqual(self.sites[21], {("IMF2DBuffer_Lock2D", 110)})
        self.assertEqual(self.sites[23], {("IMF2DBuffer_Lock2D", 128)})
        self.assertEqual(self.sites[65], {("IMFSourceReader_GetServiceForStream", 383)})
        self.assertEqual(self.sites[72], {("IMFVideoSampleAllocatorEx_AllocateSample", 425)})
        self.assertTrue({2, 11, 14, 19, 20, 25, 29, 30, 59, 60, 64, 69, 85, 87}.isdisjoint(self.sites))
        self.assertNotIn("D3D11CreateDevice", {row[0] for row in self.rows})

    def test_repeated_labels(self):
        for ln, site in ((51, 277), (63, 378), (56, 277), (86, 480)):
            self.assertEqual(self.sites[ln], {("IMFSourceReader_SetCurrentMediaType", site)})
        for ln, site in ((43, 261), (61, 363), (81, 261)):
            self.assertEqual(self.sites[ln], {("IMFDXGIDeviceManager_ResetDevice", site)})

    def test_reject_changed_source_or_record(self):
        with self.assertRaises(ValueError):
            mfdxgi_results.bind(self.source.replace("if (b2)", "if (!b2)"), self.output)
        for altered in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                mfdxgi_results.bind(self.source, altered)
        for ln in self.sites:
            altered = self.output.copy()
            altered[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                mfdxgi_results.bind(self.source, altered)
        for a, b in ((10, 11), (21, 23), (27, 28), (45, 51), (65, 64), (72, 69)):
            altered = self.output.copy()
            altered[a - 1] = a, self.output[b - 1][1]
            with self.subTest(line=a), self.assertRaises(ValueError):
                mfdxgi_results.bind(self.source, altered)


if __name__ == "__main__":
    unittest.main()
