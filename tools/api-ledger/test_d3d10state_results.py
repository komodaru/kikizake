"""Pin the attested pipeline-state rows and the loud-mismatch behavior."""

from collections import Counter
from pathlib import Path
import unittest

import windows
import d3d10state_results


ROOT = Path(__file__).resolve().parents[2]

EXPECTED = {
    ("d3d10draw", "tri-0"): {
        "ID3D10Device_CreateVertexShader": 1,
        "ID3D10Device_VSSetShader": 1,
        "ID3D10Device_CreatePixelShader": 1,
        "ID3D10Device_PSSetShader": 1,
        "ID3D10Device_CreateInputLayout": 1,
        "ID3D10Device_IASetInputLayout": 1,
        "ID3D10Device_OMSetRenderTargets": 1,
        "ID3D10Device_IASetVertexBuffers": 1,
        "ID3D10Device_IASetPrimitiveTopology": 1,
        "ID3D10Device_Draw": 1,
    },
    ("d3d10draw", "ids-4-3-3"): {"ID3D10Device_DrawInstanced": 1},
    ("d3d10draw", "scissor-0-1"): {
        "ID3D10Device_CreateRasterizerState": 1,
        "ID3D10Device_RSSetState": 1,
        "ID3D10Device_RSSetScissorRects": 1,
    },
    ("d3d10draw", "viewport-2"): {"ID3D10Device_RSSetViewports": 1},
    ("d3d10draw", "blend-28-1"): {
        "ID3D10Device_ClearRenderTargetView": 1,
        "ID3D10Device_CreateBlendState": 1,
        "ID3D10Device_OMSetBlendState": 1,
    },
    ("d3d10draw", "probe-depth-alone"): {
        "ID3D10Device_ClearDepthStencilView": 1,
        "ID3D10Device_CreateDepthStencilState": 1,
        "ID3D10Device_OMSetDepthStencilState": 1,
    },
    ("d3d10draw", "ld-2"): {"ID3D10Device_PSSetShaderResources": 1},
    ("d3d10draw", "sample-1-0"): {
        "ID3D10Device_CreateSamplerState": 1,
        "ID3D10Device_PSSetSamplers": 1,
    },
    ("d3d10res", "resolve-28"): {
        "ID3D10Device_ClearRenderTargetView": 2,
        "ID3D10Device_ResolveSubresource": 2,
    },
    ("d3d10res", "seq-3"): {"ID3D10Texture1D_Map": 1},
    ("d3d10res", "view-b-bufex"): {
        "ID3D10Device1_CreateShaderResourceView1": 1,
        "ID3D10ShaderResourceView1_GetDesc1": 1,
    },
}


class PinnedState(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {}
        cls.output = {}
        for suite in ("d3d10draw", "d3d10res"):
            cls.inputs[suite] = windows.cases((ROOT / f"cases/{suite}.txt").read_text(encoding="utf8"))
            cls.output[suite] = windows.cases((ROOT / f"golden/{suite}-32/stdout.txt").read_text(encoding="utf8"))

    def bind(self, suite, case, lines=None, output=None):
        return d3d10state_results.bind(
            suite,
            case,
            self.inputs[suite][case][1] if lines is None else lines,
            self.output[suite][case][1] if output is None else output,
        )

    def test_recorded_rows(self):
        for (suite, case), wanted in EXPECTED.items():
            rows = self.bind(suite, case)
            counts = Counter(api for api, cmd, ln, result in rows)
            self.assertEqual(counts, Counter(wanted), f"{suite}/{case}")
            for api, cmd, ln, result in rows:
                self.assertIn((ln, result), self.output[suite][case][1])
                self.assertIn(cmd, dict(self.inputs[suite][case][1]))

    def test_unpinned_cases_are_silent(self):
        self.assertFalse(self.bind("d3d10draw", "tri-1"))
        self.assertFalse(self.bind("d3d10res", "data-28"))
        self.assertFalse(d3d10state_results.bind("d3d11draw", "tri-0", [], []))

    def test_mutated_output_fails_loudly(self):
        for suite, case in EXPECTED:
            output = self.output[suite][case][1].copy()
            n, row = output[-1]
            output[-1] = n, row[:-1] + ("1" if row[-1] == "0" else "0")
            with self.assertRaises(ValueError, msg=f"{suite}/{case}"):
                self.bind(suite, case, output=output)

    def test_truncated_output_fails_loudly(self):
        for suite, case in EXPECTED:
            output = self.output[suite][case][1]
            with self.assertRaises(ValueError, msg=f"{suite}/{case}"):
                self.bind(suite, case, output=output[:-1])

    def test_mutated_command_fails_loudly(self):
        suite, case = "d3d10draw", "scissor-0-1"
        lines = self.inputs[suite][case][1].copy()
        n, command = lines[11]
        lines[11] = n, command.replace("2 3 6 7", "2 3 6 6")
        with self.assertRaises(ValueError):
            self.bind(suite, case, lines=lines)


if __name__ == "__main__":
    unittest.main()
