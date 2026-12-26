from collections import Counter
import tempfile
from pathlib import Path
from supplement import snapshot
import unittest

import dx_windows_archive as archive


class WindowsArchiveTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        cls.root = Path(tmp.name)
        snapshot(cls.root)

    def test_exact_scoped_results(self):
        rows = list(archive.collect(self.root))
        self.assertEqual(Counter((r[0], r[1]) for r in rows),
                         {("D3D12", "32"): 3, ("DXGI", "32"): 10})
        self.assertTrue(all("d3d12-wait" not in r[6] for r in rows))
        for arch in ("32",):
            self.assertIn(("DXGI", arch, "IDXGIFactory4.EnumWarpAdapter", "factory", "software_warp_enumeration",
                           "runner/dxgi.c#L47", f"golden/dxgi-{arch}/stdout.txt#L4",
                           "warp vendor 1414 device 8c flags 2"), rows)

    def test_cutoff_nonzero_exit_wrong_sources_wrong_arch_and_missing_cases(self):
        path = self.root / "golden/dxgi-32/stdout.txt"
        raw = path.read_bytes()
        cases = (self.root / "cases/dxgi.txt").read_text(encoding="utf-8")
        pin = archive.PINS["dxgi"][0]
        review = archive.match
        self.assertEqual(len(review("dxgi", "32", pin, pin, "0", cases, raw)), 10)
        self.assertFalse(review("dxgi", "32", pin, pin, "0", cases, raw[:-5]))
        self.assertFalse(review("dxgi", "32", pin, pin, "125", cases, raw))
        self.assertFalse(review("dxgi", "32", "different", pin, "0", cases, raw))
        self.assertFalse(review("dxgi", "unknown", pin, pin, "0", cases, raw))
        self.assertFalse(review("dxgi", "32", pin, pin, "0", "", raw))


if __name__ == "__main__":
    unittest.main()
