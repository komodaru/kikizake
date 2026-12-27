"""Check the two codec size results against their inherited COM methods."""

from pathlib import Path
import unittest

from catalog import Catalog
import mfwmv_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MfwmvResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mfwmv")
        cls.output = windows.probe_output(ROOT, "mfwmv", "32")

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mfwmv"), mfwmv_results.SOURCE)
        rows = mfwmv_results.bind(self.source, self.output)
        self.assertEqual([row[2] for row in rows], [7, 9])
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        for name, site, ln, text in rows:
            self.assertEqual(catalog.resolve(name), {("Windows.Win32.Media.MediaFoundation",
                                                      "IMFAttributes", name.split("_")[1])})
            self.assertEqual((ln, text), self.output[ln - 1])
            self.assertIn(name + "(", self.source.splitlines()[site - 1])

    def test_reject_wrong_stream_or_missing_result(self):
        with self.assertRaises(ValueError):
            mfwmv_results.bind(self.source.replace("MF_MT_USER_DATA", "MF_MT_SUBTYPE"), self.output)
        for altered in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                mfwmv_results.bind(self.source, altered)
        for a, b in ((7, 9), (9, 26)):
            altered = self.output.copy()
            altered[a - 1] = a, self.output[b - 1][1]
            with self.assertRaises(ValueError):
                mfwmv_results.bind(self.source, altered)


if __name__ == "__main__":
    unittest.main()
