"""Changes that internally consistent ledgers alone cannot detect."""
import unittest

from formal_gaps import case_regressions, coverage, domain_regressions, proof_regressions, regressions, unstable


class Coverage(unittest.TestCase):
    def check_changes(self, **changes):
        base = dict(unresolved="OPEN open", sampled="B sampled\nC spec-only", unproven="D")
        current = base | changes
        return list(regressions({"D"}, base.get, current.get))

    def test_rejects_new_gaps_and_weaker_reach(self):
        self.assertEqual(self.check_changes(
            unproven="D\nE", unresolved="OPEN open\nF assumed", sampled="A sampled\nB spec-only",
        ), [
            "E: new formal gap",
            "F assumed: new unresolved entry",
            "A: implementation reach every -> sampled",
            "B: implementation reach sampled -> spec-only",
        ])

    def test_removing_clause_and_ledger_entry_together_is_detected(self):
        docs = ["A measured | suite | behavior"]
        before = coverage(docs, "f exhaustive A")
        for after in [coverage([], ""), coverage([], "f exhaustive A"), coverage(docs, "f native A")]:
            self.assertEqual(list(proof_regressions(before, after)), [
                "A: settled clause or formal evidence removed",
            ])

    def test_an_exhaustive_test_cannot_hide_loss_of_a_proof_backend(self):
        docs = ["A doc | reference | behavior"]
        for kind in ["kani", "lean", "tla"]:
            before = coverage(docs, f"f {kind} A\ng exhaustive A")
            after = coverage(docs, "g exhaustive A\nh exhaustive A")
            self.assertEqual(list(proof_regressions(before, after)), [f"A: last {kind} proof removed"])
            renamed = coverage(docs, f"renamed {kind} A")
            self.assertEqual(list(proof_regressions(before, renamed)), [])

    def test_case_ledger_cannot_trade_old_answers_for_new_ones(self):
        before = "gdi\t32\tfirst\n"
        after = "gdi\t32\tsecond\ngdi\t64\tfirst\ngdi\t32\tadded\n"
        self.assertEqual(list(case_regressions(before, after, lambda *_: {"first", "second"}, set())), [
            "gdi-32 second: previously modeled case now unmodeled",
            "gdi-64 first: previously modeled case now unmodeled",
        ])
        self.assertEqual(list(case_regressions(before, "", lambda *_: {"first"}, set())), [])

    def test_only_an_answer_shown_unstable_may_be_withdrawn(self):
        listed = unstable("# comment\nfirst    golden 73, a later run 00\nsecond\n")
        self.assertEqual(listed, {"first"})
        self.assertEqual(list(case_regressions(
            "", "gdi\t32\tfirst\ngdi\t32\tsecond\n", lambda *_: {"first", "second"}, listed,
        )), ["gdi-32 second: previously modeled case now unmodeled"])

    def test_new_clauses_must_reach_the_model(self):
        for reach in ["sampled", "spec-only"]:
            self.assertEqual(self.check_changes(sampled=f"NEW {reach}"), [
                f"NEW: implementation reach every -> {reach}",
            ])

    def test_accepts_existing_debt_and_improvements(self):
        self.assertEqual(self.check_changes(), [])
        self.assertEqual(self.check_changes(
            unproven="", unresolved="", sampled="C sampled",
        ), [])

    def test_domain_records_are_not_coverage_clauses(self):
        docs = ["A measured | suite | behavior"]
        plain = coverage(docs, "f exhaustive A")
        recorded = coverage(docs, "f exhaustive A | every byte pair")
        self.assertEqual(plain, recorded)

    def test_new_exhaustive_laws_must_record_their_domain(self):
        before = "f exhaustive A"
        self.assertEqual(list(domain_regressions(before, before)), [])
        self.assertEqual(list(domain_regressions(before, "f exhaustive A | every byte")), [])
        self.assertEqual(list(domain_regressions(before, "f exhaustive A\ng exhaustive A")), [
            "g: exhaustive law without a finite-domain record",
        ])
        # renaming touches the registration: the renamed law must carry the record
        self.assertEqual(list(domain_regressions(before, "renamed exhaustive A")), [
            "renamed: exhaustive law without a finite-domain record",
        ])
        self.assertEqual(list(domain_regressions(before, "")), [])


if __name__ == "__main__":
    unittest.main()
