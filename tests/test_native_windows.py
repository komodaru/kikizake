"""Selection and fail-closed receipts for the native Rust API CI gate."""
import importlib.util
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("native_windows", ROOT / "tools/ci/native_windows.py")
native = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(native)


class Selection(unittest.TestCase):
    def test_changed_only_and_pilot(self):
        self.assertEqual(native.select(["tests/windows_rpc_api.rs", "tests/windows.rs",
                                        "tests/windows_nls_fold_api.rs", "tests/windows_rpc_api.rs"]),
                         (["tests/windows_rpc_api.rs"], ["tests/windows_nls_fold_api.rs"]))
        self.assertEqual(native.select(["README.md"]), ([], []))
        self.assertEqual(native.select(["tools/ci/native_windows.py"]),
                         ([native.PILOT], []))
        self.assertEqual(native.select([".github/workflows/test.yml", native.PILOT]),
                         ([native.PILOT], []))

    def test_every_x86_only_suite_is_left_to_an_x86_step(self):
        # An x86-only suite runs zero tests on x64, which the x64 gate rejects.
        only_x86 = {
            path.relative_to(ROOT).as_posix()
            for path in (ROOT / "tests").glob("windows_*_api.rs")
            if '#![cfg(all(windows, target_arch = "x86"))]' in path.read_text(encoding="utf-8")
        }
        self.assertEqual(only_x86, native.X86)
        workflow = (ROOT / ".github/workflows/test.yml").read_text(encoding="utf-8")
        for path in sorted(native.X86):
            self.assertIn(f"--test {Path(path).stem}", workflow)

    def test_event_base(self):
        a, b, c = "a" * 40, "b" * 40, "c" * 40
        with patch.object(native.subprocess, "check_output",
                          side_effect=[f"{c} {a} {b}\n".encode(), b"tests/windows_rpc_api.rs\0"]):
            self.assertEqual(native.changed(ROOT, "pull_request", a, b),
                             ["tests/windows_rpc_api.rs"])
        with patch.object(native.subprocess, "check_output",
                          return_value=f"{c} {b} {a}\n".encode()):
            with self.assertRaises(ValueError):
                native.changed(ROOT, "pull_request", a, b)
        with patch.object(native.subprocess, "run") as fetch, patch.object(
                native.subprocess, "check_output", return_value=b"README.md\0"):
            self.assertEqual(native.changed(ROOT, "push", a, ""), ["README.md"])
            fetch.assert_called_once_with(["git", "fetch", "--no-tags", "--depth=1", "origin", a],
                                          cwd=ROOT, check=True)
        with self.assertRaises(ValueError):
            native.changed(ROOT, "push", "0" * 40, "")
        self.assertIsNone(native.changed(ROOT, "schedule", "", ""))

    def test_target_identity(self):
        path = native.PILOT
        name = Path(path).stem
        target = {"kind": ["test"], "test": True, "name": name,
                  "src_path": str(ROOT / path)}
        package = {"id": "root", "manifest_path": str(ROOT / "Cargo.toml"),
                   "targets": [target],
                   "features": {"default": ["contract-bindings"],
                                "contract-bindings": ["win32-contract-bindings/generated"]}}
        pkg, wanted = native.targets(ROOT, [path], {"packages": [package]})
        self.assertEqual(pkg, "root")
        self.assertEqual(wanted, {name: (ROOT / path).resolve()})
        for features in ({}, {"default": ["contract-bindings", "extra"],
                              "contract-bindings": ["win32-contract-bindings/generated"]},
                         {"default": ["contract-bindings"], "contract-bindings": []}):
            with self.assertRaises(ValueError):
                native.targets(ROOT, [path], {"packages": [{**package, "features": features}]})
        with self.assertRaises(ValueError):
            native.targets(ROOT, [path], {"packages": [{**package, "targets": [
                {**target, "required-features": ["contract-bindings"]}]}]})
        with self.assertRaises(ValueError):
            native.targets(ROOT, ["tests/windows_unknown_api.rs"], {"packages": [package]})

    def test_cargo_runs_exact_validated_target(self):
        receipt = "running 1 test\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
        for name, flags in ((Path(native.PILOT).stem, ["--no-default-features"]),
                            ("windows_rpc_api", []), ("windows_hard_com_contracts_api", [])):
            with self.subTest(name=name), patch.object(
                    native.subprocess, "run", return_value=subprocess.CompletedProcess([], 0, receipt)) as run:
                self.assertEqual(native.run_suite(ROOT, name), (1, 0))
                run.assert_called_once_with(
                    ["cargo", "test", "--locked", "-p", "kikizake", "--target", native.TARGET,
                     *flags, "--test", name, "--", "--format", "terse", "--color", "never"],
                    cwd=ROOT, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
        with patch.object(native.subprocess, "run") as run, self.assertRaises(ValueError):
            native.run_suite(ROOT, "--no-default-features")
        run.assert_not_called()


class Receipt(unittest.TestCase):
    def test_nonzero_complete(self):
        line = "test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s"
        self.assertEqual(native.verify_output("running 3 tests\n..i\n" + line + "\n", 0), (2, 1))
        for out, status in (
            ("running 3 tests\n..i\n" + line, 1),
            ("running 0 tests\n" + line.replace("2 passed", "0 passed").replace("1 ignored", "0 ignored"), 0),
            ("running 1 test\n" + line.replace("2 passed", "0 passed"), 0),
            ("running 3 tests\n" + line.replace("0 filtered", "1 filtered"), 0),
            ("running 3 tests\n" + line.replace("0 failed", "1 failed"), 0),
            ("running 2 tests\n" + line, 0),
            ("running 3 tests\n" + line + "\n" + line, 0),
            ("running 3 tests\n..", 0),
            ("running 3 tests\n" + line + "\nextra", 0),
        ):
            with self.subTest(out=out, status=status), self.assertRaises(ValueError):
                native.verify_output(out, status)


if __name__ == "__main__":
    unittest.main()

