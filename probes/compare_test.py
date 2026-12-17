#!/usr/bin/env python3
"""Issue-backed quarantine never hides a new probe, crash, timeout or missing output."""
from pathlib import Path
import subprocess
import json
import re
import shutil
import sys
import tempfile
import unittest

import compare
import golden
import plan

HERE = Path(__file__).resolve().parent
ISSUE = "https://github.com/a-kaibu/masu/issues/105"


class Quarantine(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.ref, self.got = self.root / "ref", self.root / "got"
        self.ref.mkdir()
        self.got.mkdir()
        self.quarantine = self.root / "quarantine.tsv"
        self.quarantine.write_text(f"old-probe-32\t{ISSUE}\tExisting compatibility gap.\n")
        self.quarantine.with_suffix(".json").write_text(json.dumps({
            "old-probe-32": compare.quarantine_lines(["want Windows", "got  different"], {}, {})
        }))

    def probe(self, name="old-probe-32", result="different\n", exit="0"):
        for root, text, code in [(self.ref, "Windows\n", "0"), (self.got, result, exit)]:
            d = root / name
            d.mkdir()
            if text is not None:
                (d / "stdout.txt").write_text(text)
            (d / "exit").write_text(code + "\n")
        plan.write(str(self.got), "test", "compare_test", sorted(plan.probes(str(self.got))))

    def run_compare(self, quarantine=True):
        args = [sys.executable, str(HERE / "compare.py"), str(self.ref), str(self.got)]
        if quarantine:
            args += ["--quarantine", str(self.quarantine)]
        return subprocess.run(args, capture_output=True, text=True, check=False)

    def test_existing_gap_is_visible_and_linked(self):
        self.probe()
        self.assertEqual(self.run_compare(False).returncode, 1)
        p = self.run_compare()
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("1 skipped", p.stdout)
        self.assertIn(ISSUE, p.stdout)
        self.assertIn("different", p.stdout)

    def test_new_difference_in_quarantined_probe_fails(self):
        self.probe(result="different\nnew corruption\n")
        self.assertEqual(self.run_compare().returncode, 1)

    def test_partly_fixed_probe_still_passes_and_a_changed_line_fails(self):
        # (the accepted difference, with a line both share)
        d_ref, d_got = self.ref / "old-probe-32", self.got / "old-probe-32"
        self.probe(result="different\n")
        (d_ref / "stdout.txt").write_text("Windows\nshared\n")
        (d_got / "stdout.txt").write_text("different\nshared\n")
        self.assertEqual(self.run_compare().returncode, 0)
        # (a line accepted as "got  different" that now reads differently)
        (d_got / "stdout.txt").write_text("different again\nshared\n")
        p = self.run_compare()
        self.assertEqual(p.returncode, 1)
        self.assertIn("1 accepted by its quarantine", p.stdout)
        self.assertIn("different again", p.stdout)
        self.assertIn("quarantine candidates", p.stdout)

    def test_fewer_lines_than_accepted_are_skipped_not_failed(self):
        accepted = compare.quarantine_lines(["want Windows", "got  different", "want two", "got  deux"], {}, {})
        self.quarantine.with_suffix(".json").write_text(json.dumps({"old-probe-32": accepted}))
        self.probe(result="different\n")
        p = self.run_compare()
        self.assertEqual(p.returncode, 0, p.stdout)
        self.assertIn("1 skipped", p.stdout)

    def test_missing_snapshot_does_not_allow_blanket_skip(self):
        self.probe()
        self.quarantine.with_suffix(".json").unlink()
        self.assertEqual(self.run_compare().returncode, 1)

    def test_same_image_summary_does_not_hide_different_pixels(self):
        want = {"frame": (2, 1, 0, ["000000000000"])}
        old = {"frame": (2, 1, 0, ["ff0000010000"])}
        new = {"frame": (2, 1, 0, ["ff0000000100"])}
        summary = [compare.image_diff("frame", want["frame"], old["frame"], None, "p")]
        self.assertEqual(summary, [compare.image_diff("frame", want["frame"], new["frame"], None, "p")])
        self.assertNotEqual(compare.quarantine_lines(summary, want, old),
                            compare.quarantine_lines(summary, want, new))

    def test_new_probe_still_fails(self):
        self.probe("new-probe-32")
        self.assertEqual(self.run_compare().returncode, 1)

    def test_crashes_and_timeouts_still_fail(self):
        self.probe(exit="139")
        self.assertEqual(self.run_compare().returncode, 1)
        (self.got / "old-probe-32/exit").write_text("?\n")
        self.assertEqual(self.run_compare().returncode, 1)

    def test_missing_and_empty_output_still_fail(self):
        self.probe(result=None)
        self.assertEqual(self.run_compare().returncode, 1)
        (self.got / "old-probe-32/stdout.txt").write_text("")
        self.assertEqual(self.run_compare().returncode, 1)

    def test_fixed_probe_is_reported_as_passing_not_skipped(self):
        self.probe(result="Windows\n")
        p = self.run_compare()
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("1 ok", p.stdout)
        self.assertIn("0 skipped", p.stdout)

    def test_issue_and_reason_are_required_and_blanket_globs_rejected(self):
        for line in ["*\t" + ISSUE + "\tgap", "old-probe-32\tTODO\tgap", "old-probe-32\t" + ISSUE + "\t"]:
            self.quarantine.write_text(line + "\n")
            with self.assertRaises(ValueError):
                compare.read_quarantine(self.quarantine)


class Plan(unittest.TestCase):
    """A run that compared nothing, or less than it planned, fails."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.ref, self.got = self.root / "ref", self.root / "got"
        for n in ("a-32", "b-32"):
            d = self.ref / n
            d.mkdir(parents=True)
            (d / "stdout.txt").write_text("same\n")
            (d / "exit").write_text("0\n")
        self.got.mkdir()

    def result(self, n):
        d = self.got / n
        d.mkdir()
        (d / "stdout.txt").write_text("same\n")
        (d / "exit").write_text("0\n")

    def run_compare(self, *extra):
        return subprocess.run([sys.executable, str(HERE / "compare.py"), str(self.ref), str(self.got), *extra],
                              capture_output=True, text=True, check=False)

    def test_empty_result_directory_fails(self):
        # (the review's reproduction: one Windows answer, nothing on sake's side)
        p = self.run_compare()
        self.assertEqual(p.returncode, 1, p.stdout)
        self.assertIn("no run plan", p.stdout)

    def test_all_planned_and_answered_passes(self):
        for n in ("a-32", "b-32"):
            self.result(n)
        plan.write(str(self.got), "node", "test", ["a-32", "b-32"])
        p = self.run_compare("--require-plan", "node")
        self.assertEqual(p.returncode, 0, p.stdout)
        self.assertIn("2 ok", p.stdout)

    def test_planned_probe_without_result_fails(self):
        self.result("a-32")
        plan.write(str(self.got), "node", "test", ["a-32", "b-32"])
        p = self.run_compare()
        self.assertEqual(p.returncode, 1, p.stdout)
        self.assertIn("b-32: planned but not run", p.stdout)

    def test_planned_probe_without_windows_answer_or_result_fails(self):
        self.result("a-32")
        plan.write(str(self.got), "node", "test", ["a-32", "c-32"])
        self.assertEqual(self.run_compare().returncode, 1)

    def test_unselected_probes_are_counted_not_failed(self):
        self.result("a-32")
        plan.write(str(self.got), "node-a", "filter a", ["a-32"])
        p = self.run_compare()
        self.assertEqual(p.returncode, 0, p.stdout)
        self.assertIn("1 not selected", p.stdout)

    def test_plan_listing_nothing_fails(self):
        plan.write(str(self.got), "node", "filter matched nothing", [])
        p = self.run_compare()
        self.assertEqual(p.returncode, 1, p.stdout)
        self.assertIn("list no probe", p.stdout)

    def test_intentionally_empty_shard_is_fine_beside_others(self):
        self.result("a-32")
        plan.write(str(self.got), "node", "test", ["a-32"])
        plan.write(str(self.got), "browser-3of4", "no GPU probe in this shard", [])
        p = self.run_compare("--require-plan", "node", "--require-plan", "browser-3of4")
        self.assertEqual(p.returncode, 0, p.stdout)

    def test_lost_shard_fails(self):
        self.result("a-32")
        plan.write(str(self.got), "node", "test", ["a-32"])
        p = self.run_compare("--require-plan", "node", "--require-plan", "browser-0of4")
        self.assertEqual(p.returncode, 1, p.stdout)
        self.assertIn("'browser-0of4' missing", p.stdout)

    def test_malformed_plan_is_rejected(self):
        (self.got / ".plan").mkdir()
        (self.got / ".plan" / "node").write_text("a-32\n")
        with self.assertRaises(ValueError):
            plan.read(str(self.got))

    def test_run_sh_writes_its_plan_before_running(self):
        exe = self.root / "exe"
        exe.mkdir()
        for n in ("x-32", "y-32"):
            (exe / f"{n}.exe").write_text("")
        (exe / "browser.txt").write_text("y-32\n")
        out = self.root / "out"
        # (SAKE set: the node runner; a stand-in that exits at once)
        fake = self.root / "fake.js"
        fake.write_text("process.exit(0)\n")
        subprocess.run(["bash", str(HERE / "run.sh"), str(exe), str(out)], env={**__import__("os").environ, "SAKE": str(fake)},
                       capture_output=True, text=True, check=True)
        self.assertEqual(plan.read(str(out)), {"node": {"x-32"}})


class ArchivedTabControl(unittest.TestCase):
    """Archived Win32 tab transitions and the real source-bound comparison path."""

    names = ("tabctl-32", "tabctl-64")
    root = HERE.parent / "golden" / "probes"

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.ref, self.got = (Path(self.tmp.name) / kind for kind in ("ref", "got"))
        self.ref.mkdir()
        self.got.mkdir()
        for name in self.names:
            fixture = self.root / name
            self.assertEqual((fixture / "src").read_text().strip(), golden.src_hash(name))
            self.assertEqual((fixture / "exit").read_text().strip(), "0")
            shutil.copytree(fixture, self.ref / name)
            shutil.copytree(fixture, self.got / name, ignore=shutil.ignore_patterns("src"))
        plan.write(str(self.got), "archived-replay", "offline fixture self-control", self.names)

    def run_compare(self):
        return subprocess.run([sys.executable, "-B", str(HERE / "compare.py"), str(self.ref), str(self.got),
                               "--require-plan", "archived-replay"], capture_output=True, text=True, check=False)

    def test_real_source_bound_replay_compares_both_arches(self):
        result = self.run_compare()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("2 ok", result.stdout)
        self.assertIn("0 stale", result.stdout)
        for name in self.names:
            self.assertIn(f"{name}: ok", result.stdout)

    def test_tab_selection_and_notifications_in_native_archive(self):
        call = re.compile(r"SendMessageW\(tab, TCM_([A-Z]+), (-?\d+), 0\)\s*=\s*(-?\d+)")
        note = re.compile(r"  notify code (-?\d+) id (\d+) from-tab ([01]) wparam (\d+) cursel (-?\d+)")
        click = re.compile(r"click (\d+) \(veto ([01])\)")
        changing, changed, mouse_click = -552, -551, -2
        for name in self.names:
            with self.subTest(arch=name):
                rows = (self.ref / name / "stdout.txt").read_text().splitlines()
                first_click = next(i for i, row in enumerate(rows) if click.fullmatch(row))
                prefix = rows[:first_click]
                selection = [(int(m[2]), int(m[3])) for row in prefix if (m := call.fullmatch(row))
                             and m[1] == "SETCURSEL"]
                self.assertEqual(selection, [(2, 0), (2, 2), (99, -1)])
                current = [int(m[3]) for row in prefix if (m := call.fullmatch(row)) and m[1] == "GETCURSEL"]
                self.assertEqual(current, [-1, 0, 2])  # empty, first insertion, after invalid setter
                self.assertFalse(any(row.startswith(("  notify", "  command")) for row in prefix))
                index, selected, seen = first_click, current[-1], []
                while match := click.fullmatch(rows[index]):
                    dest, veto = int(match[1]), bool(int(match[2]))
                    seen.append((dest, veto))
                    expected = []
                    if dest != selected:
                        expected.append((changing, selected))
                        if not veto:
                            selected = dest
                            expected.append((changed, selected))
                    expected.append((mouse_click, selected))
                    index += 1
                    actual = []
                    while rows[index].startswith("  notify "):
                        observed = note.fullmatch(rows[index])
                        self.assertIsNotNone(observed)
                        code, control, from_tab, wparam, during = map(int, observed.groups())
                        self.assertEqual((control, from_tab, wparam), (77, 1, 77))
                        actual.append((code, during))
                        index += 1
                    self.assertEqual(actual, expected, f"{dest=}, {veto=}")
                    self.assertEqual(rows[index], f"  cursel {selected}")
                    index += 1
                self.assertEqual(seen, [(4, False), (4, False), (6, True), (0, False)])
                # Selecting 5 returns 0; removing 2 shifts selection to 4; removing 4 clears it.
                after_click = []
                for row in rows[index:]:
                    if row.startswith("after deletes:"):
                        self.assertIn("6 items, 1 rows, cursel -1", row)
                        break
                    m = call.fullmatch(row)
                    self.assertIsNotNone(m, row)
                    after_click.append((m[1], int(m[2]), int(m[3])))
                else:
                    self.fail("missing after-deletes summary")
                self.assertEqual(after_click, [("SETCURSEL", 5, 0), ("DELETEITEM", 2, 1), ("GETCURSEL", 0, 4),
                                               ("DELETEITEM", 4, 1), ("GETCURSEL", 0, -1)])

    def change_old_selection(self, name):
        # Same line and notification counts and same final selection: the parent sees new state too early.
        stdout = self.got / name / "stdout.txt"
        old = "  notify code -552 id 77 from-tab 1 wparam 77 cursel 2\n"
        data = stdout.read_text()
        self.assertEqual(data.count(old), 1)
        stdout.write_text(data.replace(old, old.replace("cursel 2", "cursel 4")))

    def test_callback_phase_difference_is_not_hidden_by_equal_counts(self):
        self.change_old_selection("tabctl-32")
        result = self.run_compare()
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("1 differ", result.stdout)
        self.assertIn("want   notify code -552 id 77 from-tab 1 wparam 77 cursel 2", result.stdout)
        self.assertIn("got    notify code -552 id 77 from-tab 1 wparam 77 cursel 4", result.stdout)
        self.assertIn("tabctl-64: ok", result.stdout)

    def test_veto_still_distinguishes_click_notice_from_selection_change(self):
        stdout = self.got / "tabctl-64" / "stdout.txt"
        data = stdout.read_text()
        at = data.index("click 6 (veto 1)\n")
        end = data.index("click 0 (veto 0)\n", at)
        before = "  notify code -2 id 77 from-tab 1 wparam 77 cursel 4"
        self.assertEqual(data[at:end].count(before), 1)
        stdout.write_text(data[:at] + data[at:end].replace(before, before.replace("code -2", "code -551"))
                          + data[end:])
        result = self.run_compare()
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("tabctl-32: ok", result.stdout)
        self.assertIn("got    notify code -551 id 77 from-tab 1 wparam 77 cursel 4", result.stdout)

    def test_source_staleness_is_still_reported(self):
        self.change_old_selection("tabctl-32")
        (self.ref / "tabctl-32" / "src").write_text("0" * 64 + "\n")
        result = self.run_compare()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("1 stale", result.stdout)
        self.assertIn("tabctl-32: stale", result.stdout)
        self.assertIn("tabctl-64: ok", result.stdout)


if __name__ == "__main__":
    unittest.main()
