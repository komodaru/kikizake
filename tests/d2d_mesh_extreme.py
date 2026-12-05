"""Verify the recorded native Direct2D FillMesh behavior on both Windows architectures."""
from difflib import unified_diff
from pathlib import Path
import subprocess
import sys


def main() -> None:
    fixtures = Path(__file__).with_name("fixtures")
    executors = Path(sys.argv[1])
    failed = False
    for kind in ("nonfinite", "wide"):
        inputs = fixtures / f"d2d_mesh_{kind}_input.txt"
        expected = (fixtures / f"d2d_mesh_{kind}_expected.txt").read_text(encoding="ascii")
        profiles = [expected]
        if kind == "nonfinite":
            # The hosted Windows runner draws a larger clipped region than the
            # local recording. Both complete traces have the same HRESULTs.
            recorded_ci = fixtures / "d2d_mesh_nonfinite_windows_ci_expected.txt"
            profiles.append(recorded_ci.read_text(encoding="ascii"))
        for arch in (32, 64):
            executor = executors / f"kikizake_d2dlimits-{arch}.exe"
            actual = subprocess.check_output([executor, inputs], encoding="ascii", timeout=30)
            if actual in profiles:
                print(f"Direct2D FillMesh {kind} fixture matches Windows x{arch}")
                continue
            diff = unified_diff(
                expected.splitlines(keepends=True),
                actual.splitlines(keepends=True),
                fromfile=f"recorded {kind} mesh",
                tofile=f"Windows x{arch} {kind}",
            )
            sys.stderr.writelines(diff)
            failed = True
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
