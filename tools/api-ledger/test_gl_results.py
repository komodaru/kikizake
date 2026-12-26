"""Check the GL bindings against the published x86 probe and Win32Metadata."""

from collections import Counter
from pathlib import Path
import re
import unittest
import tempfile

import gl_results


ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "golden/probes/gl-32"


class GlResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "probes/src/gl.c").read_text(encoding="utf-8")
        stdout = (GOLDEN / "stdout.txt").read_text(encoding="utf-8")
        cls.output = list(enumerate(stdout.splitlines(), 1))

    def test_evidence(self):
        self.assertEqual((GOLDEN / "src").read_text().strip(), gl_results.SOURCE)
        self.assertEqual((GOLDEN / "exit").read_text().strip(), "0")
        rows = gl_results.bind(self.source, self.output)
        self.assertEqual(len(rows), len(set(rows)))
        self.assertEqual({n for _, _, n, _ in rows}, set(range(1, 15)) - {1, 4})
        self.assertIn(("glGetError", 189, 8, "glCopyTexImage2D 0"), rows)
        self.assertIn(("glCopyTexImage2D", 188, 8, "glCopyTexImage2D 0"), rows)
        self.assertIn(("wglMakeCurrent", 78, 2, "current 1"), rows)
        self.assertEqual([n for api, _, n, _ in rows if api == "glReadPixels"], [5, 6, 7, 9, 10, 11])
        for api, line, n, reply in rows:
            self.assertRegex(self.source.splitlines()[line - 1], r"\b" + re.escape(api) + r"\(")
            self.assertEqual((n, reply), self.output[n - 1])
            self.assertNotIn(line, (65, 74, 83, 255))
            if reply.startswith("image "):
                self.assertTrue((GOLDEN / (reply.split()[1] + ".png")).is_file())

    def test_image_record(self):
        reply = "image clear 64 64 1"
        name = gl_results.image_path(ROOT, reply)
        self.assertEqual(name, "golden/probes/gl-32/clear.png")
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            with self.assertRaises(ValueError):
                gl_results.image_path(root, reply)
            (root / name).parent.mkdir(parents=True)
            (root / name).write_bytes(b"bad header")
            with self.assertRaises(ValueError):
                gl_results.image_path(root, reply)

            (root / name).write_bytes((ROOT / name).read_bytes()[:-1])
            with self.assertRaises(ValueError):
                gl_results.image_path(root, reply)

    def test_catalog(self):
        names = {api for api, *_ in gl_results.bind(self.source, self.output)}
        counts = Counter()
        with (ROOT / "target/win32.tsv").open(encoding="utf-8") as catalog:
            for line in catalog:
                fields = line.rstrip("\r\n").split("\t")
                if fields[1] == "function" and fields[4] in names:
                    counts[fields[4]] += 1
                    self.assertEqual(fields[2], "Windows.Win32.Graphics.OpenGL")
                    self.assertEqual(fields[5].lower(), "opengl32.dll")
                    self.assertEqual(fields[6], fields[4])
        self.assertEqual(counts, Counter(names))

    def test_changed_control_flow(self):
        for old, new in (
            ("!rc ||", "!rc &&"), ("glReadPixels(", "if (0) glReadPixels("),
            ("wglDeleteContext(rc)", "1 /* wglDeleteContext(rc) */"),
            ('shot("textures", 2);', 'if (0) shot("textures", 2);'),
        ):
            with self.subTest(old=old), self.assertRaises(ValueError):
                gl_results.bind(self.source.replace(old, new), self.output)

    def test_rejected_replies(self):
        for n, value in (
            (1, "skip pixel format 0"), (2, "skip wglCreateContext"), (2, "current 0"),
            (5, "clear: glGetError 0x502"), (6, "image raster 64 64 2 extra"),
            (7, "image textures 64 64 2\n"), (8, "glCopyTexImage2D 0x500"),
            (12, "wglSwapLayerBuffers main 0"), (13, "glGetError 0x502"), (14, "wglDeleteContext 0"),
        ):
            changed = self.output.copy()
            changed[n - 1] = (n, value)
            with self.subTest(n=n), self.assertRaises(ValueError):
                gl_results.bind(self.source, changed)
        for changed in (self.output[:-1], self.output + self.output[:1], self.output[::-1]):
            with self.assertRaises(ValueError):
                gl_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
