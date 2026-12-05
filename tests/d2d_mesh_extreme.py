"""Verify the recorded native Direct2D FillMesh behavior on both Windows architectures."""
from difflib import unified_diff
from pathlib import Path
import subprocess
import sys


# These cases draw the infinite mesh directly into an 8x8 target.
X86_VARIABLE_COVERAGE = {
    "mesh-before-draw",
    "mesh-before-target-recreation",
    "mesh-before-empty-operations",
    "mesh-and-fill-same-draw",
    "baked-quarter-turn-mesh",
}
MESH_PIXEL = "38108493"


def x86_nonfinite_trace(trace: str) -> str:
    """Compare the deferred failure and persistence of the x86 mesh."""
    lines = trace.splitlines(keepends=True)
    name = ""
    previous = None
    for i, line in enumerate(lines):
        if line.startswith("case "):
            name = line.removeprefix("case ").strip()
            previous = None
        if name not in X86_VARIABLE_COVERAGE or line != "px 0 8 8 32\n":
            continue
        mask = []
        for j in range(i + 1, i + 9):
            if j >= len(lines) or len(lines[j]) != 65:
                raise ValueError(f"{name}: incomplete 8x8 readback")
            pixels = [lines[j][offset:offset + 8] for offset in range(0, 64, 8)]
            mask.extend(pixel == MESH_PIXEL for pixel in pixels)
            lines[j] = "".join("00000000" if pixel == MESH_PIXEL else pixel for pixel in pixels) + "\n"
        if not any(mask):
            raise ValueError(f"{name}: infinite mesh contributed no pixels")
        if previous is not None and mask != previous:
            raise ValueError(f"{name}: infinite mesh coverage changed between readbacks")
        previous = mask
    return "".join(lines)


def main() -> None:
    fixtures = Path(__file__).with_name("fixtures")
    executors = Path(sys.argv[1])
    failed = False
    for kind in ("nonfinite", "wide"):
        inputs = fixtures / f"d2d_mesh_{kind}_input.txt"
        expected = (fixtures / f"d2d_mesh_{kind}_expected.txt").read_text(encoding="ascii")
        for arch in (32, 64):
            executor = executors / f"kikizake_d2dlimits-{arch}.exe"
            actual = subprocess.check_output([executor, inputs], encoding="ascii", timeout=30)
            reference = expected
            if kind == "nonfinite" and arch == 32:
                try:
                    reference = x86_nonfinite_trace(expected)
                    actual = x86_nonfinite_trace(actual)
                except ValueError as error:
                    print(f"Windows x86 nonfinite mesh: {error}", file=sys.stderr)
                    failed = True
                    continue
            if actual == reference:
                print(f"Direct2D FillMesh {kind} fixture matches Windows x{arch}")
                continue
            diff = unified_diff(
                reference.splitlines(keepends=True),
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
