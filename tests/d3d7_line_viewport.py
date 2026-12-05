"""Compare guard-band line draws across Direct3D 7 software viewports."""

from itertools import product
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from d3d7_triangle_viewport import CLEAR

BACKING = (19, 13)
FULL = (0, 0, *BACKING)
VIEWPORTS = ((0, 0, 6, 6), (1, 0, 6, 6), (2, 0, 5, 6), (2, 0, 6, 6),
             (2, 0, 7, 6), (2, 1, 6, 6), (4, 0, 6, 6))
# One line crosses the horizontal guard planes at half a 28.4 unit
# in X. The other crosses the vertical planes at half a unit in Y.
LINES = ((34143, 68189, -33705, -67507), (68308, 42747, -67324, -42023))
GOURAUD_COLOR = "776f7700"
VERTICAL_PHASE_VIEWS = {(0, 0, 6, 6), (1, 0, 6, 6), (2, 0, 5, 6),
                        (2, 0, 7, 6), (4, 0, 6, 6)}


def inside(viewport, point):
    left, top, width, height = viewport
    x, y = point
    return left <= x < left + width and top <= y < top + height


def expected_inset(full, viewport, line_index, reversed_line, offset):
    expected = {point: color for point, color in full.items() if inside(viewport, point)}
    if reversed_line or offset != (0, 0):
        return expected
    if line_index == 0 and viewport in VERTICAL_PHASE_VIEWS:
        for y in (1, 3, 5):
            old = ((y + 7) // 2, y)
            new = (old[0] - 1, y)
            if inside(viewport, old):
                if expected.pop(old, None) != GOURAUD_COLOR:
                    raise ValueError(f"Expected the full-target line at {old}")
            if inside(viewport, new):
                expected[new] = GOURAUD_COLOR
    elif line_index == 1 and viewport == (2, 1, 6, 6):
        expected[5, 6] = GOURAUD_COLOR
    return expected


def case(name, device, line):
    width, height = BACKING
    yield f"case {name}"
    yield "d3d 7"
    yield f"d3ddev {device} 32 {width} {height}"
    yield "d3drs set 22 1"
    yield "d3drs set 9 2"
    coordinates = " ".join(map(str, line))
    for viewport in (FULL, *VIEWPORTS):
        yield f"d3dviewport 0 0 {width} {height}"
        yield "d3dclear 0x00020509"
        yield "d3dviewport " + " ".join(map(str, viewport))
        yield f"d3dline 0xff00a0f0/0xfff04000 {coordinates}"
        yield "d3ddump"
    yield "end"


def expect(lines, expected, context):
    actual = next(lines, None)
    if actual != expected:
        raise ValueError(f"{context}: expected {expected!r}, got {actual!r}")


def read_frame(lines, context):
    width, height = BACKING
    expect(lines, "d3dviewport ok", context)
    expect(lines, "d3dviewport ok", context)
    expect(lines, f"dd rt {width} {height} 32", context)
    pixels = {}
    for y in range(height):
        row = next(lines, "")
        if len(row) != 8 * width:
            raise ValueError(f"{context}: invalid row {y}")
        for x in range(width):
            pixel = row[8 * x:8 * (x + 1)]
            if pixel != CLEAR:
                pixels[x, y] = pixel
    return pixels


def verify(executor):
    commands = []
    cases = []
    for device, index, reverse, offset in product(
        ("rgb", "mmx"), range(len(LINES)), (False, True),
        product(range(-2, 3), repeat=2),
    ):
        x0, y0, x1, y1 = LINES[index]
        dx0, dx1 = offset
        line = (x0 + dx0, y0, x1 + dx1, y1)
        if reverse:
            line = (*line[2:], *line[:2])
        name = f"guard-viewport-{device}-{index}-{int(reverse)}-{dx0}-{dx1}"
        cases.append((name, index, reverse, offset))
        commands.extend(case(name, device, line))

    with TemporaryDirectory() as directory:
        source = Path(directory) / "lines.txt"
        source.write_text("\n".join(commands) + "\n", encoding="ascii")
        result = subprocess.run([executor, source], check=True, capture_output=True, text=True, timeout=120)

    lines = iter(result.stdout.splitlines())
    expect(lines, "kikizake d3d7", "header")
    for name, index, reverse, offset in cases:
        expect(lines, f"case {name}", name)
        expect(lines, "d3d ok", name)
        expect(lines, "d3ddev ok", name)
        full = read_frame(lines, name)
        if not full:
            raise ValueError(f"{name}: expected visible pixels on the full target")
        for viewport in VIEWPORTS:
            context = f"{name}, viewport {viewport}"
            actual = read_frame(lines, context)
            expected = expected_inset(full, viewport, index, reverse, offset)
            if actual != expected:
                changed = sorted(point for point in actual.keys() | expected.keys()
                                 if actual.get(point) != expected.get(point))
                raise ValueError(f"{context}: unexpected pixel changes at {changed}")
    expect(lines, "done", "end")
    expect(lines, None, "end")
    print(f"Verified {len(cases) * len(VIEWPORTS)} inset Direct3D 7 guard-band line draws.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]) / "kikizake_d3d7-32.exe")
