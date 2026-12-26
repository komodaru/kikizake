"""Check both Direct3D 8 device loops and the distinct Set/Get call sites."""

from collections import Counter
import csv
from pathlib import Path
import tempfile
import unittest

import d3d8state_archive as probe
import windows


class D3d8stateArchiveTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        cls.root = Path(tmp.name)
        cls.sha = probe.snapshot(cls.root)
        cls.output = windows.probe_output(cls.root, probe.PROBE, "32")
        cls.rows = probe.collect(cls.root)

    def test_record_and_calls(self):
        lines = windows.probe_text(self.root, probe.PROBE).splitlines()
        sites = Counter()
        by_line = {}
        self.assertEqual(len(self.rows), 548)
        self.assertEqual(len(set(self.rows)), 548)
        for name, bits, source, archive, text in self.rows:
            self.assertEqual(bits, "32")
            path, site = source.split("#L")
            self.assertEqual(path, "probes/src/d3d8state.c")
            self.assertIn(name + "(", lines[int(site) - 1])
            path, line = archive.split("#L")
            self.assertEqual(path, "golden/probes/d3d8state-32/stdout.txt")
            self.assertEqual(self.output[int(line) - 1], (int(line), text))
            sites[name, int(site)] += 1
            by_line.setdefault(int(line), []).append(int(site))
        self.assertEqual(sites, {
            ("IDirect3D8_CreateDevice", 26): 2,
            ("IDirect3DDevice8_GetRenderState", 31): 400,
            ("IDirect3DDevice8_GetTextureStageState", 39): 120,
            ("IDirect3DDevice8_SetRenderState", 45): 12,
            ("IDirect3DDevice8_GetRenderState", 46): 12,
            ("IDirect3DDevice8_Release", 49): 2,
        })
        self.assertEqual(len(by_line), 536)
        self.assertEqual(set(range(1, 649)) - by_line.keys(),
                         {ln for ln, text in self.output if ": Get 0x8876086c" in text})
        for base in (0, 324):
            self.assertEqual(by_line[base + 1], [26])
            for offset in range(258, 318):
                self.assertEqual(by_line[base + offset], [39])
            for offset in range(318, 324):
                self.assertEqual(by_line[base + offset], [45, 46])
            self.assertEqual(by_line[base + 324], [49])

    def test_reject_changed_archives(self):
        for name, before, after in (
            ("src", probe.SOURCE, "stale"),
            ("exit", "0", "1"),
            ("stdout.txt", "0 rs 7 = 0x1", "0 rs 7 = 0x2"),
            ("stdout.txt", "0, reads 0 0x1", "0, reads 0x8876086c 0x1"),
            ("stdout.txt", "1 Release 0", ""),
        ):
            with self.subTest(name=name, before=before):
                path = self.root / probe.ARCHIVE / name
                original = path.read_bytes()
                try:
                    path.write_bytes(original.replace(before.encode(), after.encode()))
                    with self.assertRaises(ValueError):
                        probe.collect(self.root)
                finally:
                    path.write_bytes(original)

    def test_reject_changed_source_even_with_updated_stamp(self):
        path = self.root / "probes/src/d3d8state.c"
        stamp = self.root / probe.ARCHIVE / "src"
        source, old = path.read_bytes(), stamp.read_bytes()
        try:
            path.write_bytes(source.replace(b"s, g, v", b"g, s, v"))
            stamp.write_bytes(windows.probe_src_hash(self.root, probe.PROBE).encode())
            with self.assertRaises(ValueError):
                probe.collect(self.root)
        finally:
            path.write_bytes(source)
            stamp.write_bytes(old)

    def test_export(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "report"
            probe.generate(self.root, self.sha, out)
            self.assertEqual({p.name for p in out.iterdir()}, {"commit.txt", "d3d8-windows-evidence.csv"})
            self.assertEqual((out / "commit.txt").read_text().strip(), self.sha)
            with (out / "d3d8-windows-evidence.csv").open(encoding="utf-8-sig", newline="") as stream:
                reader = csv.reader(stream)
                self.assertEqual(next(reader), ["symbol", "arch_bits", "source", "archive", "result"])
                self.assertEqual(list(map(tuple, reader)), self.rows)


if __name__ == "__main__":
    unittest.main()
