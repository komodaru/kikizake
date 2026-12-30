"""Direct3D 9 setter evidence is paired exhaustively before it counts."""

from pathlib import Path
import unittest

import windows
import d3d9set_results


ROOT = Path(__file__).resolve().parents[2]


class SetEach(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = windows.cases((ROOT / "cases/d3d9.txt").read_text(encoding="utf8"))
        cls.output = windows.cases((ROOT / "golden/d3d9-32/stdout.txt").read_text(encoding="utf8"))

    def bind(self, case="set-each", lines=None, output=None):
        return d3d9set_results.setters(
            case,
            self.inputs["set-each"][1] if lines is None else lines,
            self.output["set-each"][1] if output is None else output,
        )

    def test_recorded_rows(self):
        rows = self.bind()
        apis = sorted(api for api, cmd, ln, reply in rows)
        self.assertEqual(apis, [
            "IDirect3DDevice9_SetRenderState",
            "IDirect3DDevice9_SetSamplerState",
            "IDirect3DDevice9_SetTextureStageState",
        ])
        for api, cmd, ln, reply in rows:
            self.assertIn((ln, reply), self.output["set-each"][1])
            self.assertIn(cmd, dict(self.inputs["set-each"][1]))
            operation = dict(self.inputs["set-each"][1])[cmd]
            self.assertEqual(operation.split()[1], "set")
            # The sampled getter answer is the distinctive programmed value.
            self.assertNotIn("baadcafe", reply)

    def test_other_cases_are_silent(self):
        self.assertFalse(self.bind(case="defaults", lines=[], output=[]))
        self.assertFalse(self.bind(lines=[], output=[]))

    def test_mutated_reply_drops_everything(self):
        output = self.output["set-each"][1].copy()
        n, reply = output[100]
        output[100] = n, reply[:-1] + ("0" if reply[-1] != "0" else "1")
        self.assertFalse(self.bind(output=output))

    def test_truncated_streams_drop_everything(self):
        self.assertFalse(self.bind(lines=self.inputs["set-each"][1][:-1]))
        self.assertFalse(self.bind(output=self.output["set-each"][1][:-1]))

    def test_mispaired_commands_drop_everything(self):
        lines = self.inputs["set-each"][1].copy()
        lines[530], lines[531] = lines[531], lines[530]
        self.assertFalse(self.bind(lines=lines))


if __name__ == "__main__":
    unittest.main()
