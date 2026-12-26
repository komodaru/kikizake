"""Pin the x86 results to complete resource reads, including the final slice."""

from collections import Counter
from pathlib import Path
import unittest

import windows


ROOT = Path(__file__).resolve().parents[2]


class ResourceReads(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = windows.cases((ROOT / "cases/d3d10res.txt").read_text(encoding="utf8"))
        cls.output = windows.cases((ROOT / "golden/d3d10res-32/stdout.txt").read_text(encoding="utf8"))

    def bind(self, case, inputs=None, output=None):
        return windows.d3d10_readbacks(
            case,
            self.inputs[case][1] if inputs is None else inputs,
            self.output[case][1] if output is None else output,
        )

    def test_recorded_readbacks(self):
        results = Counter()
        for case in self.output:
            for symbol, cmd, line, value in self.bind(case):
                self.assertIn((line, value), self.output[case][1])
                operation = dict(self.inputs[case][1])[cmd].split()[0]
                results[symbol, operation] += 1
        self.assertEqual(results, {
            ("ID3D10Buffer_Map", "read"): 4,
            ("ID3D10Texture2D_Map", "read"): 1,
            ("ID3D10Texture3D_Map", "read"): 1,
            ("ID3D10Device_UpdateSubresource", "update"): 2,
            ("ID3D10Device_CopySubresourceRegion", "copysub"): 1,
            ("ID3D10Device_CopyResource", "copy"): 1,
        })

    def test_truncated_or_changed_read(self):
        for case, last in [("data-28", 6), ("data3d-28", 18), ("data-buffer", 12)]:
            output = self.output[case][1].copy()
            self.assertFalse(self.bind(case, output=output[:last]))
            n, row = output[last]
            output[last] = n, row[:-1] + ("1" if row[-1] == "0" else "0")
            self.assertFalse(self.bind(case, output=output))

    def test_command_alignment(self):
        for case in ("data-28", "data3d-28", "data-buffer"):
            inputs = self.inputs[case][1].copy()
            self.assertFalse(self.bind(case, inputs=inputs[1:]))
            inputs[2] = inputs[2][0], "read 0 1 16 1 1"
            self.assertFalse(self.bind(case, inputs=inputs))

    def test_region_excludes_uninitialized_bytes(self):
        output = self.output["data-buffer"][1].copy()
        n, row = output[10]
        output[10] = n, "ff" * 8 + row[16:]
        self.assertEqual(len(self.bind("data-buffer", output=output)), 8)
        for invalid in ("gg" + row[2:], row[:16] + "00" * 16 + row[48:], output[12][1]):
            output[10] = n, invalid
            self.assertFalse(self.bind("data-buffer", output=output))
