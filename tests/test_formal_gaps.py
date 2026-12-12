"""Changes that internally consistent ledgers alone cannot detect."""
import unittest

from formal_gaps import regressions


class Coverage(unittest.TestCase):
    def check_changes(self, **changes):
        base = dict(unresolved="OPEN open", sampled="B sampled\nC spec-only", unproven="D")
        current = base | changes
        return list(regressions({"D"}, {"A", "B", "C"}, base.get, current.get))

    def test_rejects_new_gaps_and_weaker_reach(self):
        self.assertEqual(self.check_changes(
            unproven="D\nE", unresolved="OPEN open\nF assumed", sampled="A sampled\nB spec-only",
        ), [
            "E: new formal gap",
            "F assumed: new unresolved entry",
            "A: implementation reach every -> sampled",
            "B: implementation reach sampled -> spec-only",
        ])

    def test_accepts_existing_debt_and_improvements(self):
        self.assertEqual(self.check_changes(), [])
        self.assertEqual(self.check_changes(
            unproven="", unresolved="", sampled="C sampled\nD spec-only\nNEW sampled",
        ), [])


if __name__ == "__main__":
    unittest.main()
