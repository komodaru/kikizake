"""Check DrawBitmap's nonfinite source bounds on the Windows WIC target."""

from itertools import product
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

WIDTH, HEIGHT = 10, 9
CLEAR = "392913ff"
MARKER = "7311dfff"
BITMAP = (
    "11452fff2ea654ff4b0779ff68689eff85c9c3ffa22ae8ff"
    "bf8b0dffdcec32fff94d57ff16ae7cff330fa1ff5070c6ff"
)
TRANSFORMS = ("1 0 0 1 0 0", "1 .25 .5 1 0 0")
# A finite bound beyond the bitmap clips to the same edge as infinity.
# A missing control rectangle indicates a draw that leaves the target clear.
SOURCES = (
    ("left-open", "-inf .25 4 3", "-1024 .25 4 3", True),
    ("right-open", ".25 0 inf 2.5", ".25 0 1024 2.5", True),
    ("reversed", "inf 3 -inf 0", "1024 3 -1024 0", True),
    ("top-open", ".25 -inf 3.5 2", ".25 -1024 3.5 2", True),
    ("bottom-open", "0 1 4 inf", "0 1 4 1024", True),
    ("outside-left", "-inf 0 -1 3", "-1024 0 -1 3", False),
    ("outside-right", "9 0 inf 3", "9 0 1024 3", False),
    ("same-positive", "inf 0 inf 3", None, False),
    ("same-negative", "0 -inf 4 -inf", None, False),
    ("nan-left", "NaN 0 2 3", None, False),
    ("nan-bottom", "0 0 2 NaN", None, False),
)


def frame(name, source, dst, mode, dpi, transform, aa):
    yield f"case {name}"
    yield f"d2target {WIDTH} {HEIGHT}"
    yield f"d2aa {aa}"
    yield "d2clear 19 41 57 255"
    yield f"d2bmp 0 4 3 dpi {dpi[0]} {dpi[1]} {BITMAP}"
    yield f"d2xform {transform}"
    if source is not None:
        yield f"d2drawbmp 0 {dst} 1 {mode} {source}"
    yield "d2read"
    yield f"d2xform {TRANSFORMS[0]}"
    yield "d2fill 9 8 10 9 223 17 115 255"
    yield "d2read"
    yield "end"


def expect(lines, expected, context):
    actual = next(lines, None)
    if actual != expected:
        raise ValueError(f"{context}: expected {expected!r}, got {actual!r}")


def read_pixels(lines, context):
    expect(lines, "end 00000000", context)
    expect(lines, f"px 0 {WIDTH} {HEIGHT} 32", context)
    rows = [next(lines, "") for _ in range(HEIGHT)]
    if any(not re.fullmatch(rf"[0-9a-f]{{{8 * WIDTH}}}", row) for row in rows):
        raise ValueError(f"{context}: invalid bitmap readback")
    return "".join(rows)


def read_case(lines, name):
    expect(lines, f"case {name}", name)
    expect(lines, "target 00000000", name)
    expect(lines, "bmp 00000000", name)
    before = read_pixels(lines, name)
    after = read_pixels(lines, name)
    if after != before[:-8] + MARKER:
        raise ValueError(f"{name}: later fill did not update only the marker pixel")
    return before


def verify(executors):
    commands = []
    cases = []
    for source, dst, mode, dpi, transform, aa in product(
        SOURCES, ("null", "0 0 8 6"), ("nearest", "linear"),
        ((96, 96), (192, 144), (48, 72)), TRANSFORMS, ("aliased", "per"),
    ):
        label, nonfinite, control, overlaps = source
        name = f"{label}-{len(cases)}"
        paints = control is not None and (overlaps or dst != "null")
        cases.append((name, paints))
        commands.extend(frame(name, nonfinite, dst, mode, dpi, transform, aa))
        commands.extend(frame(f"{name}-control", control, dst, mode, dpi, transform, aa))

    with TemporaryDirectory() as directory:
        source = Path(directory) / "bitmap-source.txt"
        source.write_bytes(("\n".join(commands) + "\n").encode("ascii"))
        for bits in (32, 64):
            exe = executors / f"kikizake_d2dlimits-{bits}.exe"
            result = subprocess.check_output([exe, source], encoding="ascii", timeout=60)
            lines = iter(result.splitlines())
            expect(lines, "kikizake d2dlimits", f"x{bits} header")
            for name, paints in cases:
                actual = read_case(lines, name)
                control = read_case(lines, f"{name}-control")
                if actual != control:
                    raise ValueError(f"x{bits} {name}: source draw differs from its control")
                if (actual != CLEAR * (WIDTH * HEIGHT)) != paints:
                    raise ValueError(f"x{bits} {name}: unexpected destination coverage")
            expect(lines, "done", f"x{bits} end")
            expect(lines, None, f"x{bits} end")
            print(f"Verified {len(cases)} DrawBitmap source-bound pairs on Windows x{bits}.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))

