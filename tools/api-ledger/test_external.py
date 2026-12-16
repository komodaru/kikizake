import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class OfflineReport(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.script = Path(__file__).with_name("build.py")
        self.bundle = {
            "schema": 1, "suite": "rostests", "arch": "i386",
            "upstream": {"repository": "https://example.invalid/upstream", "revision": "a" * 40,
                         "license": "synthetic fixture; no upstream test code"},
            "runner": {"repository": "https://example.invalid/runner", "revision": "b" * 40},
            "native": self.artifact("native", [
                "user32:same\tok\t0\t3", "user32:delta\tok\t0\t6", "user32:native_fail\tfail\t1\t1",
                "user32:missing\tok\t0\t2", "user32:skip\tok\t0\t2", "user32:timeout\tok\t0\t2",
                "user32:blocked_api\tok\t0\t2", "user32:blocked_fixture\tok\t0\t2",
                "kernel32:unselected\tok\t0\t3",
            ]),
            "target": self.artifact("target", [
                "user32:same\tok\t0\t3", "user32:delta\tfail\t1\t6", "user32:skip\tok\t0\t0",
                "user32:timeout\ttimeout\t0\t0", "user32:blocked_api\tcrash\t4\t0",
                "user32:blocked_fixture\tfail\t1\t1", "user32:unmeasured\tok\t0\t3",
                "user32:--list\tcrash\t0\t0",
            ]),
        }
        self.bundle["target"]["details"] = {
            "user32:same": {"todo": 2, "lineage": "wine-shared"},
            "user32:skip": {"skipped": 2},
            "user32:blocked_api": {"blocker": {"kind": "unsupported_runtime_api", "code": "USER32!DEMO"}},
            "user32:blocked_fixture": {"blocker": {"kind": "fixture_dependency", "code": "missing-local-fixture"}},
        }

    def artifact(self, role, rows, suite="rostests"):
        suffix = " --native" if role == "native" else ""
        where = "Windows" if role == "native" else "sake"
        header = (f"# tests/winetest/run.py --suite {suite} --arch i386{suffix}: "
                  f"<dll>:<test> status failures executed (synthetic on {where})")
        data = ("\r\n".join([header, *rows]) + "\r\n").encode()
        name = f"{role}.tsv"
        (self.root / name).write_bytes(data)
        return {"path": name, "sha256": hashlib.sha256(data).hexdigest(), "kind": "synthetic",
                "backend": "native-windows" if suffix else "masu-sake"}

    def run_cli(self, bundle=None, *args):
        manifest = self.root / "bundle.json"
        manifest.write_text(json.dumps(self.bundle if bundle is None else bundle), encoding="utf-8")
        return subprocess.run([sys.executable, "-B", self.script, "external", manifest, *args],
                              capture_output=True, text=True, check=False)

    def test_generic_whole_dll_report_is_deterministic_and_no_coverage(self):
        result = self.run_cli(None, "--module", "user32")
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(result.stdout, self.run_cli(None, "--module", "user32").stdout)
        self.assertEqual(report["inventory"]["modules"], ["kernel32", "user32"])
        self.assertEqual(report["selected_rows"], 10)
        self.assertFalse(report["contributes_windows_api_coverage"])
        self.assertEqual(report["assertion_divergence"], "not_evaluated_aggregate_only")
        self.assertEqual(report["inputs"]["native"]["kind"], "synthetic")
        self.assertIsNone(report["inputs"]["native"]["binary_sha256"])
        rows = {r["test"].split(":")[1]: r for r in report["cases"]}
        self.assertEqual({k: v["status"] for k, v in rows.items()}, {
            "same": "aggregate_agreement", "delta": "aggregate_delta", "native_fail": "native_not_clean",
            "missing": "target_result_missing", "unmeasured": "no_native_result", "skip": "skip_only",
            "timeout": "run_incomplete", "blocked_api": "unsupported_runtime_api",
            "blocked_fixture": "fixture_dependency", "--list": "runner_error",
        })
        self.assertEqual(rows["same"]["target"]["todo"], 2)
        self.assertEqual(rows["same"]["target"]["lineage"], "wine-shared")
        self.assertIsNone(rows["same"]["native"]["todo"])
        self.assertIsNone(rows["same"]["native"]["skipped"])
        self.assertEqual(rows["skip"]["target"]["skipped"], 2)

    def test_wine_expectations_do_not_supply_an_oracle(self):
        bundle = copy.deepcopy(self.bundle)
        bundle["suite"] = "winetest"
        bundle["native"] = None
        bundle["target"] = self.artifact("target", ["ntdll:ordinary\tfail\t1\t3"], suite="winetest")
        result = self.run_cli(bundle)
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertIsNone(report["inputs"]["native"])
        self.assertEqual(report["cases"][0]["status"], "no_native_result")
        self.assertIsNone(report["cases"][0]["target"]["skipped"])

    def test_target_header_cannot_be_relabelled_native(self):
        bundle = copy.deepcopy(self.bundle)
        bundle["native"] = dict(bundle["target"], backend="native-windows")
        result = self.run_cli(bundle)
        self.assertEqual(result.returncode, 2)
        self.assertIn("declared backend", result.stderr)

    def test_synthetic_native_cannot_be_paired_with_archived_target(self):
        bundle = copy.deepcopy(self.bundle)
        bundle["target"]["kind"] = "archived"
        result = self.run_cli(bundle)
        self.assertEqual(result.returncode, 2)
        self.assertIn("synthetic results cannot be paired", result.stderr)

    def test_bad_hash_path_or_missing_module_never_returns_a_report(self):
        for change, message in (
            ({"sha256": "0" * 64}, "SHA-256 mismatch"),
            ({"path": "../outside"}, "inside the manifest directory"),
        ):
            bundle = copy.deepcopy(self.bundle)
            bundle["target"].update(change)
            result = self.run_cli(bundle)
            self.assertEqual(result.returncode, 2)
            self.assertIn(message, result.stderr)
            self.assertEqual(result.stdout, "")
        self.assertEqual(self.run_cli(None, "--module", "nothing").returncode, 2)

    def test_skips_are_attributed_to_the_side_with_zero_checks(self):
        bundle = copy.deepcopy(self.bundle)
        bundle["native"] = self.artifact("native", ["ucrtbase:_ordinary\tok\t0\t2"])
        bundle["native"]["details"] = {"ucrtbase:_ordinary": {"skipped": 1}}
        bundle["target"] = self.artifact("target", ["ucrtbase:_ordinary\tok\t0\t0"])
        result = self.run_cli(bundle)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["cases"][0]["status"], "no_checks_observed")

    def test_duplicate_aggregate_never_counts_twice(self):
        bundle = copy.deepcopy(self.bundle)
        bundle["target"] = self.artifact("target", ["user32:same\tok\t0\t3"] * 2)
        result = self.run_cli(bundle)
        self.assertEqual(result.returncode, 2)
        self.assertIn("duplicate", result.stderr)


if __name__ == "__main__":
    unittest.main()
