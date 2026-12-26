"""One returned BOOL per isolated x86 GdiAlphaBlend command."""

from collections import Counter
from pathlib import Path
import unittest

import windows


ROOT = Path(__file__).resolve().parents[2]


class BlendResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = windows.cases((ROOT / "cases/blend.txt").read_text(encoding="utf8"))
        golden = ROOT / "golden/blend-32"
        cls.answers = windows.cases((golden / "stdout.txt").read_text(encoding="utf8"))
        if (golden / "src").read_text().strip() != windows.source_digest(ROOT, "blend"):
            raise ValueError("stale blend recording")

    def test_boolean_reply(self):
        totals = Counter()
        for case, (_, lines) in self.cases.items():
            output = self.answers[case][1]
            rows = windows.alpha_result(lines, output)
            calls = [n for n, s in lines if s.startswith("alphablend ")]
            self.assertEqual([cmd for _, cmd, _, _ in rows], calls)
            for api, _, ln, reply in rows:
                self.assertEqual(api, "GdiAlphaBlend")
                self.assertEqual([(n, s) for n, s in output if s.startswith("ret ")], [(ln, reply)])
                totals[reply] += 1
        self.assertEqual(totals, {"ret 1": 371, "ret 0": 85})

    def test_ambiguous_or_missing_return(self):
        lines = self.cases["constant-0"][1]
        replies = self.answers["constant-0"][1]
        for changed in (replies[1:], replies + replies[:1], [(0, "ret 2")] + replies[1:]):
            self.assertEqual(windows.alpha_result(lines, changed), [])
        for extra in ("transparent 0", "patblt 0", lines[-2][1]):
            self.assertEqual(windows.alpha_result([(0, extra)] + lines, replies), [])


if __name__ == "__main__":
    unittest.main()
