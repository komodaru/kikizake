"""Check changed states separately from the direct OpenGL queries."""

from pathlib import Path
import unittest

from catalog import Catalog
import opengl_state
import windows


ROOT = Path(__file__).resolve().parents[2]


class OpenGLState(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        golden = ROOT / "golden/opengl-32"
        if (golden / "src").read_text().strip() != windows.source_digest(ROOT, "opengl"):
            raise ValueError("stale OpenGL recording")
        if (golden / "exit").read_text().strip() != "0":
            raise ValueError("incomplete OpenGL recording")
        cls.inputs = windows.cases((ROOT / "cases/opengl.txt").read_text(encoding="utf8"))
        cls.answers = windows.cases((golden / "stdout.txt").read_text(encoding="utf8"))

    def test_distinct_setters(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        seen = set()
        for case in opengl_state.SITES:
            lines, output = self.inputs[case][1], self.answers[case][1]
            for name, cmd, ln, result in opengl_state.bind(case, lines, output):
                self.assertEqual(catalog.resolve(name), {("Windows.Win32.Graphics.OpenGL", "Apis", name)})
                self.assertNotIn(name, seen)
                seen.add(name)
                self.assertEqual(dict(lines)[cmd].split()[:2], ["gl", name])
                self.assertEqual(dict(output)[ln], result)
                self.assertTrue(result.startswith("get "))
        self.assertEqual(len(seen), 26)
        self.assertFalse(opengl_state.bind("gap-forms-0", [], []))

    def test_baselines(self):
        for case, sites in opengl_state.SITES.items():
            lines = [c for _, c in self.inputs[case][1]]
            for name, setter, previous, query, _ in sites:
                command = lines[query - 1]
                self.assertTrue(all(c.startswith("glget ") for c in lines[setter:query]))
                if previous:
                    self.assertEqual(lines[previous - 1], command)
                    intervening = [c for c in lines[previous:setter - 1] if c.split()[:2] == ["gl", name]]
                    if name == "glStencilOp":
                        # GL_STENCIL_PASS_DEPTH_FAIL is the second argument.
                        # The first call retains KEEP, the second sets ZERO.
                        self.assertEqual(command, "glget i 0xb95 1")
                        self.assertEqual(intervening, ["gl glStencilOp 0 0x1e00 0x1e01"])
                        self.assertEqual(lines[setter - 1], "gl glStencilOp 0x1e00 0 0x1e01")
                    else:
                        self.assertEqual(intervening, [])
                else:
                    _, kind, pname, count = command.split()
                    base = "defaults-" + kind + "-32"
                    defaults = self.inputs[base][1]
                    self.assertEqual(defaults[0][1], lines[0])
                    i, = [i for i, (_, c) in enumerate(defaults) if c.startswith(f"glget {kind} {pname} ")]
                    baseline = self.answers[base][1][i][1]
                    prefix = "get " + pname[2:] + " = "
                    self.assertEqual(baseline, prefix + opengl_state.DEFAULTS[command] + " -" * (16 - int(count)))

    def test_distinguish_neighbor_queries(self):
        for case, result in [
            ("set-values-11", "get b11 = 43960000"),
            ("set-values-12", "get b21 = 430e7a00"),
            ("set-values-5", "get c10 = 0 1 0 3"),
            ("set-values-18", "get ba2 = 5000 1 16384 0"),
        ]:
            rows = opengl_state.bind(case, self.inputs[case][1], self.answers[case][1])
            self.assertEqual([row[3] for row in rows], [result])

    def test_reject_altered_recordings(self):
        case = "set-blendfunc"
        lines, output = self.inputs[case][1], self.answers[case][1]
        changed = output.copy()
        changed[5] = (changed[5][0], output[2][1])
        for commands, replies in [(lines, changed), (lines[1:], output), (lines, output[:-1]),
                                  (lines[::-1], output), (lines, output[::-1])]:
            with self.assertRaises(ValueError):
                opengl_state.bind(case, commands, replies)


if __name__ == "__main__":
    unittest.main()
