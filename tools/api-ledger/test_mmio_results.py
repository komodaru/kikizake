"""Check all three RIFF walks and the separately reported x86 file readback."""

from pathlib import Path
import unittest

from catalog import Catalog
import mmio_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MmioResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mmio")
        cls.output = windows.probe_output(ROOT, "mmio", "32")
        cls.rows = mmio_results.bind(cls.source, cls.output)

    def test_sites(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mmio"), mmio_results.SOURCE)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 67)
        self.assertEqual(len(set(self.rows)), 67)
        self.assertEqual(len({name for name, *_ in self.rows}), 11)
        self.assertEqual(set(range(1, 72)) - {ln for _, _, ln, _ in self.rows},
                         {17, 18, 20, 38, 39, 41, 57, 58, 60, 61})
        for name, site, ln, text in self.rows:
            ns = "Storage.FileSystem" if name == "ReadFile" else "Media.Multimedia"
            self.assertEqual(catalog.resolve(name), {("Windows.Win32." + ns, "Apis", name)})
            self.assertIn(name + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, text))
            if name in ("mmioDescend", "mmioAscend", "mmioCreateChunk"):
                self.assertIn(": 0 id ", text)
            elif name == "mmioClose":
                self.assertEqual(text, "close 0")

    def test_walks(self):
        for start, label in [(3, "mem 1 err 0"), (24, "file 1"), (43, "buffered 1")]:
            self.assertEqual(self.output[start - 2][1], "open " + label)
            rows = [(name, site, ln - start, text) for name, site, ln, text in self.rows
                    if start <= ln < start + 18]
            self.assertEqual(len(rows), 17)
            self.assertEqual([r for r in rows if r[2] == 2], [
                ("mmioRead", 30, 2, "read 4 pos 24"), ("mmioSeek", 31, 2, "read 4 pos 24")])
            self.assertIn(("mmioSeek", 36, 7, "pos after odd 48"), rows)
            self.assertEqual([r for r in rows if r[2] == 13],
                             [("mmioRead", site, 13, "read past 8: 1 2 3 4 5 6 7 8 again 0") for site in (46, 49)])
            self.assertIn(("mmioSeek", 54, 16, "pos after missing 86"), rows)

    def test_written_chunks(self):
        name, site, ln, text = self.rows[-1]
        self.assertEqual((name, site, ln), ("ReadFile", 116, 71))
        label, payload = text.split(": ")
        data = bytes.fromhex(payload)
        self.assertEqual(label, f"written {len(data)}")
        self.assertEqual(data[:4], b"RIFF")
        self.assertEqual(int.from_bytes(data[4:8], "little"), len(data) - 8)
        self.assertEqual(data[8:16], b"WAVEfmt ")
        self.assertEqual(int.from_bytes(data[16:20], "little"), 16)
        self.assertEqual(data[36:40], b"odd ")
        self.assertEqual(int.from_bytes(data[40:44], "little"), 3)
        self.assertEqual(data[44:], b"xyz\x00")

    def test_reject_changed_recording(self):
        altered = self.output.copy()
        altered[42] = (43, self.output[43][1])
        for output in [altered, self.output[:-1], self.output[::-1], [(2, self.output[0][1])] + self.output[1:]]:
            with self.assertRaises(ValueError):
                mmio_results.bind(self.source, output)
        with self.assertRaises(ValueError):
            mmio_results.bind(self.source.replace("SEEK_CUR", "SEEK_END"), self.output)


if __name__ == "__main__":
    unittest.main()
