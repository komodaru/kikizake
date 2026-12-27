from pathlib import Path
import unittest

import windows
from windows import opengl_queries as gl


class TestBindings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        root = Path(__file__).resolve().parents[2]
        cls.inputs = windows.cases((root / "cases/opengl.txt").read_text(encoding="utf8"))
        cls.outputs = windows.cases((root / "golden/opengl-32/stdout.txt").read_text(encoding="utf8"))

    def test_snapshot(self):
        hits = []
        for case, (_, output) in self.outputs.items():
            commands = self.inputs[case][1]
            for name, command, line, reply in gl.bind(case, commands, output):
                self.assertIn(command, dict(commands))
                self.assertIn((line, reply), output)
                hits.append(name)
        self.assertEqual(len(hits), 24)
        self.assertEqual(len(set(hits)), 24)

    def test_mutations(self):
        for case, (_, sites) in gl.SITES.items():
            a, b = self.inputs[case][1], self.outputs[case][1]
            for name, i, q, r, e, *_ in sites:
                for inputs, j, wrong in [(True, i, "gl glFinish"), (True, q, "glget i 0xdead 1"),
                                         (False, r, "get dead = -"), (False, e, "glerr 501"),
                                         (False, 1, "glctx set failed 87")]:
                    with self.subTest(name=name, wrong=wrong):
                        x, y = list(a), list(b)
                        seq = x if inputs else y
                        seq[j-1] = seq[j-1][0], wrong
                        with self.assertRaises(ValueError):
                            gl.bind(case, x, y)

    def test_shift(self):
        k = "set-values-20"
        a, b = self.inputs[k][1], self.outputs[k][1]
        for changed in [b[:-1], b + b[-1:], b[:14] + b[15:16] + b[14:15] + b[16:]]:
            with self.assertRaises(ValueError):
                gl.bind(k, a, changed)
