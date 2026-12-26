"""Check the x86 case bindings separately from the GL image probe."""

from pathlib import Path
import unittest

from catalog import Catalog
import opengl_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class OpenGLCaseResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        golden = ROOT / "golden/opengl-32"
        if (golden / "src").read_text().strip() != windows.source_digest(ROOT, "opengl"):
            raise ValueError("stale OpenGL recording")
        if (golden / "exit").read_text().strip() != "0":
            raise ValueError("incomplete OpenGL recording")
        cls.inputs = windows.cases((ROOT / "cases/opengl.txt").read_text(encoding="utf8"))
        cls.answers = windows.cases((golden / "stdout.txt").read_text(encoding="utf8"))

    def test_unique_api_and_line_attribution(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        seen = set()
        self.assertEqual(list(self.inputs), list(self.answers))
        for case, (_, lines) in self.inputs.items():
            output = self.answers[case][1]
            rows = opengl_results.bind(case, lines, output)
            self.assertEqual(bool(rows), case in opengl_results.SITES)
            for name, cmd, ln, reply in rows:
                matches = catalog.resolve(name)
                self.assertEqual(len(matches), 1, name)
                identity = next(iter(matches))
                namespace = "Gdi" if name == "wglSwapMultipleBuffers" else "OpenGL"
                self.assertEqual(identity[0], "Windows.Win32.Graphics." + namespace)
                self.assertNotIn(identity, seen)
                seen.add(identity)
                self.assertIn((ln, reply), output)
                words = dict(lines)[cmd].split()
                if words[0] in ("glq", "glr"):
                    self.assertEqual(name, words[1])
                if words[0] == "gltexq":
                    base = {"level": "LevelParameter", "param": "Parameter", "env": "Env", "gen": "Gen"}
                    self.assertEqual(name, "glGetTex" + base[words[1]] + words[-2] + "v")
        self.assertEqual(len(seen), 42 + 71)

    def test_changed_current_attributes(self):
        case = "gap-forms-0"
        lines = self.inputs[case][1]
        output = self.answers[case][1]
        defaults = dict(reply.split(" = ", 1) for _, reply in self.answers["defaults-f-32"][1] if " = " in reply)
        for key, (_, initial) in opengl_results._DEFAULTS.items():
            self.assertEqual(defaults["get " + key].split(" -")[0], initial)
        rows = opengl_results.bind(case, lines, output)
        self.assertEqual(len(rows), 71)
        commands = {line: i for i, (line, _) in enumerate(lines)}
        for name, cmd, ln, reply in rows:
            index = commands[cmd]
            self.assertEqual(lines[index][1].split()[1], name)
            query = lines[index + 1][1]
            self.assertEqual(query.split()[:3], ["glget", "f", "0x" + reply.split()[1]])
            ordinal = sum(text.startswith("glget ") for _, text in lines[:index + 2])
            self.assertEqual(output[ordinal], (ln, reply))
        names = {row[0] for row in rows}
        self.assertTrue({"glColor3b", "glIndexubv", "glTexCoord3d", "glNormal3fv", "glRasterPos2d"} <= names)
        self.assertFalse({"glTexCoord3i", "glTexCoord3s", "glRasterPos4sv"} & names)

    def test_only_public_predicates(self):
        rows = {}
        for case in opengl_results.SITES:
            for name, _, _, reply in opengl_results.bind(case, self.inputs[case][1], self.answers[case][1]):
                rows[name] = reply
        self.assertEqual(rows["glGetString"], "str 0 = (null)")
        self.assertEqual(rows["glGetPointerv"], "q 1")
        self.assertEqual(rows["wglGetCurrentDC"], "glcur 1 1")
        self.assertEqual(rows["wglGetProcAddress"], "wglx proc 1")
        self.assertEqual(rows["wglCreateLayerContext"], "wglx layerctx 1 0")
        self.assertNotIn("glGenLists", rows)
        self.assertFalse(any("Font" in name for name in rows))
        self.assertEqual(rows["SetPixelFormat"], "glctx set failed 87")
        self.assertEqual(rows["glRenderMode"], "ret 2")

    def test_reject_mismatched_calls_and_replies(self):
        for case in opengl_results.SITES:
            lines = self.inputs[case][1]
            output = self.answers[case][1]
            for name, cmd, ln, _ in opengl_results.bind(case, lines, output):
                changed = [(i, text + " extra" if i == cmd else text) for i, text in lines]
                with self.subTest(api=name), self.assertRaises(ValueError):
                    opengl_results.bind(case, changed, output)
                altered = [(i, text + " extra" if i == ln else text) for i, text in output]
                with self.subTest(api=name), self.assertRaises(ValueError):
                    opengl_results.bind(case, lines, altered)
            for altered in (output[:-1], output + output[:1], output[::-1]):
                with self.subTest(case=case), self.assertRaises(ValueError):
                    opengl_results.bind(case, lines, altered)

    def test_wrong_repeated_observation(self):
        case = "gap-select-0"
        output = self.answers[case][1].copy()
        # Keep valid record numbers and token types but give the return on
        # entry to selection to the call that actually leaves selection.
        output[3] = (output[3][0], output[1][1])
        with self.assertRaises(ValueError):
            opengl_results.bind(case, self.inputs[case][1], output)


if __name__ == "__main__":
    unittest.main()
