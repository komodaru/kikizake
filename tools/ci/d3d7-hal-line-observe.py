"""One-time native D3D7 HAL line measurement; no WARP backend assumption."""
import json
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

W, H = 40, 36
LINES = {
    "clear": None,
    "horizontal": (64, 128, 256, 128),
    "exact": (341, -3, 572, 228),
    "lower": (341, -3, 572, 227),
    "upper": (341, -3, 572, 229),
    "reverse": (572, 228, 341, -3),
    "inside": (341, 29, 572, 260),
    "inside_reverse": (572, 260, 341, 29),
}


def case(name, coords):
    rows = [f"case {name}", "d3d 7", f"d3ddev hal 565 {W} {H}", "d3drs set 22 1", "d3dclear 0"]
    if coords is not None:
        rows.append("d3dline 0xffffffff " + " ".join(map(str, coords)))
    return [*rows, "d3ddump", "end"]


def read(stdout):
    output = iter(stdout.splitlines())

    def expect(expected):
        actual = next(output, None)
        if actual != expected:
            raise ValueError(f"expected {expected!r}, got {actual!r}")

    expect("kikizake d3d7dev")
    frames = {}
    for name in LINES:
        for expected in (f"case {name}", "d3d ok", "d3ddev ok", f"dd rt {W} {H} 16"):
            expect(expected)
        lit = []
        for y in range(H):
            row = next(output, "")
            if not re.fullmatch(f"(?:0000|ffff){{{W}}}", row):
                raise ValueError(f"{name}: unexpected 565 row {y}: {row!r}")
            lit.extend([x, y] for x in range(W) if row[4*x:4*x+4] == "ffff")
        frames[name] = lit
    expect("done")
    if next(output, None) is not None:
        raise ValueError("unexpected trailing executor output")
    if frames["clear"]:
        raise ValueError("cleared target is not black")
    control = frames["horizontal"]
    if not 10 <= len(control) <= 14 or any(y != 8 or not 3 <= x <= 17 for x, y in control):
        raise ValueError(f"unexpected horizontal positive control: {control!r}")
    if any(not frame for name, frame in frames.items() if name != "clear"):
        raise ValueError("at least one diagonal produced no pixels")
    return frames


def main():
    with TemporaryDirectory() as directory:
        fixture = Path(directory) / "d3d7-line.txt"
        fixture.write_text("\n".join(row for name, coords in LINES.items() for row in case(name, coords)) + "\n",
                           encoding="ascii")
        try:
            result = subprocess.run([str(Path(sys.argv[1]).resolve()), str(fixture)],
                                    check=True, capture_output=True, text=True, timeout=45)
        except subprocess.CalledProcessError as error:
            raise RuntimeError(f"native executor failed: {error.stderr}; tail: {error.stdout[-500:]}") from error
    if result.stderr.strip():
        raise ValueError(f"unexpected native stderr: {result.stderr!r}")
    for name, lit in read(result.stdout).items():
        print("D3D7_HAL_UNKNOWN_X86", json.dumps({"case": name, "coordinates_1_16": LINES[name],
                                                  "count": len(lit), "pixels_xy": lit}))


if __name__ == "__main__":
    main()
