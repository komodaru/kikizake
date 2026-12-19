import csv
import json
import unittest

import build
import presence
import windows
from catalog import Catalog, tokens


class Rules(unittest.TestCase):
    def test_docs_alone_have_no_weight(self):
        self.assertEqual(build.state({"doc": "p", "proof": "q"}, []), 0)
        self.assertEqual(build.state({"call": "p"}, []), 2)
        self.assertEqual(build.state({"lookup": "p"}, []), 1)
        for mode in ["truncated", "differ", "repeated", "unknown"]:
            self.assertEqual(build.state({}, [mode]), 3)
        for mode in ["same", "golden"]:
            self.assertEqual(build.state({}, [mode]), 4)

    def test_floor_tracks_each_name_and_architecture(self):
        build.check_floor(["a 32", "b 64"], ["a 32"])
        with self.assertRaisesRegex(ValueError, "a 64"):
            build.check_floor(["a 32", "b 64"], ["a 32", "a 64"])

    def test_architectures(self):
        self.assertEqual(list(windows.architectures("# x86 only")), ["32"])
        self.assertEqual(list(windows.architectures("# x64 only")), ["64"])
        self.assertEqual(list(windows.architectures("case both")), ["32", "64"])

    def test_case_quality(self):
        for value in ["out golden", "out same", "out unknown"]:
            with self.assertRaises(ValueError):
                windows.trace_rows([(1, value), (2, "Arc(1) = 1")])
        self.assertEqual(windows.trace_rows([(1, "bad 3"), (2, "Arc(1) = 0")]), [])
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = ?")]), [])
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = 0"), (2, "out truncated")])[0][-1], "truncated")
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = 0"), (2, "out differ")])[0][-1], "differ")
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = 0")])[0][-1], "same")

    def test_stale_input_is_rejected(self):
        h = "kikizake calls gdi-32 cases 123 src abc shirusu 444 stdout same events 12 other 0"
        for wrong in ["123", "abc", "444", "same", "other 0", "gdi-32"]:
            with self.assertRaises(ValueError):
                windows.check_header(h.replace(wrong, "X"), "gdi-32", "abc", "123", "444")
        windows.check_header(h, "gdi-32", "abc", "123", "444")

    def test_binding_needs_command_and_result(self):
        for cmd, out, n in [
            ("d2rot 0 0 0", "rot none", 0),
            ("d2rot 0 0 0", "rot ffff 0", 1),
            ("d2skew 0", "rot ffff 0", 0),
            ("d2rot 0", "skew 0000", 0),
        ]:
            self.assertEqual(len(list(windows.bound([(2, cmd)], [(3, out)], windows.RULES["d2d"]))), n)

    def test_inheritance_and_duplicates(self):
        x = "a\tmethod\tG\tIBase\tDraw\t\t"
        c = Catalog([x, x, "a\tbase\tG\tIChild\tIBase\tG\t"])
        self.assertEqual(c.resolve("IChild_Draw"), {("G", "IBase", "Draw")})
        self.assertEqual(len(c.entries), 1)
        self.assertEqual(c.entries["G", "IBase", "Draw"][3], 2)

    def test_no_comments_or_message_text(self):
        self.assertEqual(
            list(tokens('/* Arc(x) */ // RoundRect()\n print("BitBlt()"); PatBlt(0);')),
            [("print", "call", 2), ("PatBlt", "call", 2)],
        )

    def test_declarations_do_not_depend_on_results(self):
        text = "# case fake\ncase one\nd2rot 0 0 0\nbitblt 0 0\nend\nbitblt 0 0\n"
        text += "case incomplete\nbitblt 0 0\n"
        calls = presence.call_expectations("# bitblt Ignored\ndib - new@1\nbitblt BitBlt @1\n")
        self.assertEqual(
            list(presence.declarations(text, windows.RULES["d2d"], calls)),
            [("D2D1MakeRotateMatrix", "one", 3), ("BitBlt", "one", 4)],
        )

    def test_report_test_presence(self):
        out = build.REPORT
        with (out / "test-presence.csv").open(encoding="utf-8-sig", newline="") as f:
            rows = {r["id"]: r for r in csv.DictReader(f)}
        self.assertEqual(len(rows), build.PIN["names"])
        self.assertEqual(rows["Windows.Win32.Graphics.Gdi.BitBlt"]["status"], "declared")
        self.assertTrue(rows["Windows.Win32.Graphics.Gdi.BitBlt"]["case_source"].startswith("cases/"))
        self.assertTrue(all(r["case_source"] == "" for r in rows.values() if r["status"] == "no mapped declaration"))
        summary = json.loads((out / "summary.json").read_text(encoding="utf8"))
        self.assertEqual(summary["groups"]["all"]["declared"], sum(r["status"] == "declared" for r in rows.values()))

    def test_offline_index(self):
        html = (build.REPORT / "index.html").read_text(encoding="utf8")
        data = html.split('<script id="data" type="application/json">')[1].split("</script>")[0]
        payload = json.loads(data)
        self.assertEqual(len(payload["rows"]), build.PIN["names"])
        self.assertIn("Windows.Win32.Graphics.Gdi.BitBlt", payload["details"])
        self.assertEqual(payload["version"], build.VERSION)
        target = next(x for x in payload["rows"] if x[:3] == ["Graphics.Gdi", "", "BitBlt"])
        self.assertTrue(target[9][1].startswith("cases/"))
        self.assertIn('id="presence"', html)
        self.assertNotIn("/*LEDGER*/", html)

    def test_report_keys_and_counts(self):
        out = build.REPORT
        g = json.loads((out / "summary.json").read_text(encoding="utf8"))["groups"]["all"]
        with (out / "windows-api.csv").open(encoding="utf-8-sig", newline="") as f:
            rows = {r["id"]: r for r in csv.DictReader(f)}
        self.assertEqual(len(rows), build.PIN["names"])
        self.assertEqual(
            g["total"], sum(g[k] for k in "windows call_only lookup_only partial_only no_hit".split())
        )
        self.assertEqual(g["windows"], sum(r["status"] == build.TAGS[4] for r in rows.values()))
        with (out / "windows-evidence.csv").open(encoding="utf-8-sig", newline="") as f:
            obs = {(r["id"], r["arch"]) for r in csv.DictReader(f) if r["mode"] in ("golden", "same")}
        for k, v in rows.items():
            self.assertEqual(v["status"] == build.TAGS[4], any((k, a) in obs for a in ["32", "64"]))
        self.assertEqual(rows["Windows.Win32.Graphics.Gdi.BitBlt"]["status"], build.TAGS[4])
        self.assertIn("runner/wicimage.c", rows["Windows.Win32.System.Com.ISequentialStream.Read"]["runner"])

    def test_behavioral_depth_is_distinct_cases(self):
        out = build.REPORT
        with (out / "windows-evidence.csv").open(encoding="utf-8-sig", newline="") as f:
            evidence = list(csv.DictReader(f))
        # occurrences count observations, cases count the distinct cases behind them: a case
        # exercising a name many times is still one case of behavioral depth
        for r in evidence:
            self.assertLessEqual(int(r["cases"]), int(r["occurrences"]))
            self.assertGreaterEqual(int(r["cases"]), 1)
        with (out / "windows-api.csv").open(encoding="utf-8-sig", newline="") as f:
            rows = {r["id"]: r for r in csv.DictReader(f)}
        depth = json.loads((out / "summary.json").read_text(encoding="utf8"))["behavioral_depth"]
        observed = sum(1 for r in rows.values() if r["status"] == build.TAGS[4])
        self.assertEqual(sum(depth.values()), observed)
        # an unobserved name has no depth; BitBlt's golden binding runs over many blend cases
        self.assertGreaterEqual(int(rows["Windows.Win32.Graphics.Gdi.BitBlt"]["x86_cases"]), 100)
        zero = [r for r in rows.values() if r["status"] != build.TAGS[4]]
        self.assertTrue(all(r["x86_cases"] == "0" and r["x64_cases"] == "0" for r in zero))


if __name__ == "__main__":
    unittest.main()
