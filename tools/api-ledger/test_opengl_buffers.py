from pathlib import Path
import unittest

import windows
from opengl_buffers import SITES, bind

ROOT = Path(__file__).resolve().parents[2]


class Buffers(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.a = windows.cases((ROOT / "cases/opengl.txt").read_text(encoding="utf8"))
        cls.b = windows.cases((ROOT / "golden/opengl-32/stdout.txt").read_text(encoding="utf8"))

    def test_observed_names_and_words(self):
        expected = {
            "glPassThrough", "glDrawPixels", "glDrawArrays", "glEvalMesh1",
            "glEvalCoord1f", "glPushName", "glLoadName", "glCallList",
        }
        for case, (_, _, _, _, sites) in SITES.items():
            commands, replies = self.a[case][1], self.b[case][1]
            rows = bind(case, commands, replies)
            for row, site in zip(rows, sites, strict=True):
                api, line, result_line, reply = row
                name, _, command, start, span = site
                self.assertEqual(api, name)
                self.assertIn((line, command), commands)
                self.assertIn((result_line, reply), replies)
                self.assertEqual(reply.split()[start:start+len(span.split())], span.split())
                expected.remove(api)
        self.assertFalse(expected)

    def test_reject(self):
        for case in SITES:
            a, b = self.a[case][1], self.b[case][1]
            words = b[3][1].split()
            for j, wrong in [(0, "glctx failed"), (1, "ret -1"), (2, "ret -1"),
                             (3, " ".join(words[:-1])), (4, "glerr 504"),
                             (3, " ".join(words[:1]+words[2:3]+words[1:2]+words[3:]))]:
                changed = b.copy()
                changed[j] = (b[j][0], wrong)
                with self.assertRaises(ValueError):
                    bind(case, a, changed)
            for _, i, _, start, _ in SITES[case][-1]:
                x, y = a.copy(), b.copy()
                x[i-1] = (x[i-1][0], "gl glFinish")
                z = words.copy()
                z[start] = "0"
                y[3] = (y[3][0], " ".join(z))
                for lines, output in [(x,b), (a,y), (a,b[:-1]), (a,b[:1]+b)]:
                    with self.assertRaises(ValueError):
                        bind(case, lines, output)

    def test_ambiguous(self):
        for j in (0, 11, 17):
            k = f"gap-select-{j}"
            self.assertEqual(bind(k, self.a[k][1], self.b[k][1]), [])
