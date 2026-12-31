"""Failure-only diagnostics for the native mesh fixture driver (no executor runs)."""
import contextlib
import io
from pathlib import Path
import subprocess
import sys
import unittest
from unittest import mock

import d2d_mesh_extreme as mesh


class FailedRunDiagnostics(unittest.TestCase):
    def run_failure(self, error):
        stdout = io.StringIO()
        stderr = io.StringIO()
        with mock.patch.object(sys, "argv", ["d2d_mesh_extreme.py", "exe"]), \
             mock.patch.object(mesh.subprocess, "check_output", side_effect=error) as check, \
             contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            with self.assertRaises(type(error)) as raised:
                mesh.main()
        self.assertIs(raised.exception, error)
        inputs = Path(mesh.__file__).with_name("fixtures") / "d2d_mesh_nonfinite_input.txt"
        check.assert_called_once_with([Path("exe") / "kikizake_d2dlimits-32.exe", inputs],
                                      encoding="ascii", timeout=30)
        self.assertEqual(stdout.getvalue(), "")
        return stderr.getvalue()

    def test_timeout_reports_last_complete_case_with_bounded_tail(self):
        raw = b"case first\n" + b"case last\r\n" + b"x" * 1000 + b"\n" + b"\xff\ncase incomplete"
        error = subprocess.TimeoutExpired("executor", 30, output=raw)
        output = self.run_failure(error)
        self.assertIn("Windows x32 nonfinite mesh: timeout after 30s", output)
        self.assertIn(f"captured {len(raw)} bytes", output)
        self.assertIn("last complete case header: 'case last'", output)
        self.assertNotIn("last complete case header: 'case incomplete'", output)
        self.assertNotIn("x" * 257, output)
        self.assertIn("partial output:", output)

    def test_exit_code_and_text_capture_preserve_error(self):
        error = subprocess.CalledProcessError(0xc0000374, "executor", output="case example\n")
        output = self.run_failure(error)
        self.assertIn("exit 3221226356 (0xc0000374)", output)
        self.assertIn("captured 13 characters", output)
        self.assertIn("last complete case header: 'case example'", output)

    def test_no_partial_output(self):
        output = self.run_failure(subprocess.TimeoutExpired("executor", 30))
        self.assertIn("captured 0 bytes", output)
        self.assertIn("last complete case header: none", output)

    def test_success_keeps_all_four_checks_and_no_diagnostics(self):
        fixtures = Path(mesh.__file__).with_name("fixtures")
        expected = [(fixtures / f"d2d_mesh_{kind}_expected.txt").read_text(encoding="ascii")
                    for kind in ("nonfinite", "wide") for arch in (32, 64)]
        stdout = io.StringIO()
        stderr = io.StringIO()
        with mock.patch.object(sys, "argv", ["d2d_mesh_extreme.py", "exe"]), \
             mock.patch.object(mesh.subprocess, "check_output", side_effect=expected) as check, \
             contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            mesh.main()
        self.assertEqual(check.call_args_list, [
            mock.call([Path("exe") / f"kikizake_d2dlimits-{arch}.exe",
                       fixtures / f"d2d_mesh_{kind}_input.txt"], encoding="ascii", timeout=30)
            for kind in ("nonfinite", "wide") for arch in (32, 64)
        ])
        self.assertEqual(stdout.getvalue().splitlines(), [
            f"Direct2D FillMesh {kind} fixture matches Windows x{arch}"
            for kind in ("nonfinite", "wide") for arch in (32, 64)
        ])
        self.assertEqual(stderr.getvalue(), "")


if __name__ == "__main__":
    unittest.main()
