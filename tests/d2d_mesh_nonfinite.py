"""Verify the native Direct2D FillMesh sequence on both Windows architectures."""
from difflib import unified_diff
from pathlib import Path
import subprocess
import sys


def main() -> None:
    fixtures = Path(__file__).with_name("fixtures")
    inputs = fixtures / "d2d_mesh_nonfinite_input.txt"
    expected = (fixtures / "d2d_mesh_nonfinite_expected.txt").read_text(encoding="ascii")
    executors = Path(sys.argv[1])
    for arch in (32, 64):
        executor = executors / f"kikizake_d2dlimits-{arch}.exe"
        actual = subprocess.check_output([executor, inputs], encoding="ascii", timeout=30)
        if actual != expected:
            diff = unified_diff(
                expected.splitlines(keepends=True),
                actual.splitlines(keepends=True),
                fromfile="recorded",
                tofile=f"Windows x{arch}",
            )
            sys.stderr.writelines(diff)
            raise SystemExit(1)
        print(f"Direct2D FillMesh deferred error matches Windows x{arch}")


if __name__ == "__main__":
    main()
