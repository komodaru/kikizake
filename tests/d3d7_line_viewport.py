"""Compare guard-band line draws across Direct3D 7 software viewports."""

from itertools import product
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from d3d7_triangle_viewport import CLEAR

BACKING = (19, 13)
VIEWPORTS = ((0, 0, 6, 6), (1, 0, 6, 6), (2, 0, 5, 6), (2, 0, 6, 6),
             (2, 0, 7, 6), (2, 1, 6, 6), (4, 0, 6, 6))
# One line crosses the horizontal guard planes at half a 28.4 unit
# in X. The other crosses the vertical planes at half a unit in Y.
LINES = ((34143, 68189, -33705, -67507), (68308, 42747, -67324, -42023))
GOURAUD_COLOR = "776f7700"
COLOR_WIDTHS = (1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65)
COLOR_PROBE_FULL = "708eef00"
COLOR_PROBE_POWER_OF_TWO = "718ff000"
DIAGONAL_LINE = (-68537, -68537, 83596, 83596)
DIAGONAL_COLORS = ("0x3fd13c21", "0x56e3f5a1")
DIAGONAL_BACKING = (40, 40)
DIAGONAL_VIEWPORTS = ((0, 0, 17, 15), (0, 0, 17, 17), (0, 0, 19, 24),
                      (0, 0, 31, 24), (0, 0, 15, 9), (3, 3, 17, 15),
                      (3, 3, 19, 24), (3, 3, 15, 9), (2, 4, 19, 24),
                      (4, 2, 19, 24))
DIAGONAL_COLOR_SHIFTS = {(0, 0, 17, 15), (0, 0, 19, 24), (0, 0, 15, 9),
                         (3, 3, 19, 24), (4, 2, 19, 24)}
VERTICAL_PHASE_VIEWS = {(0, 0, 6, 6), (1, 0, 6, 6), (2, 0, 5, 6),
                        (2, 0, 7, 6), (4, 0, 6, 6)}

AXIS_PHASE_BACKING = (32, 32)
AXIS_PHASE_VIEWPORTS = (
    (0, 0, 16, 16), (2, 0, 16, 16), (0, 2, 16, 16), (4, 4, 16, 16),
    (2, 0, 16, 32), (0, 2, 32, 16), (0, 0, 17, 16), (0, 0, 16, 17), (0, 2, 16, 17),
)
# Pixel edits relative to the crop of a full 32-by-32 viewport.
AXIS_PHASE_PROBES = (
    ("one-end-height", (-12264, -40685, 216711, 722565), "0xbe0002cb/0xdfe439a6", {
        (0, 0, 16, 17): {(0, 14): "c8040b00", (1, 14): None},
    }),
    ("opposite-width", (531115, -385897, -452685, 329503), "0x11828905/0xe32f4581", {
        (0, 0, 17, 16): {(13, 10): None, (13, 11): "47635400"},
        (0, 2, 16, 17): {(2, 18): None, (13, 10): None, (13, 11): "47635400"},
    }),
    ("opposite-height", (504884, 454135, -712693, -640934), "0x8cbca525/0xd341319c", {
        (0, 0, 16, 17): {(6, 8): None, (6, 9): "55748800"},
        (0, 2, 16, 17): {(6, 8): None, (6, 9): "55748800"},
    }),
    ("opposite-perpendicular-width", (-787934, -962305, 485191, 592430), "0xd632e942/0x4f4d6cd0", {
        (0, 0, 17, 16): {(7, 4): "989a4100", (8, 4): None, (16, 15): "989a4100"},
    }),
)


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


def case(name, device, line, viewports=VIEWPORTS, colors="0xff00a0f0/0xfff04000", backing=BACKING):
    width, height = backing
    yield f"case {name}"
    yield "d3d 7"
    yield f"d3ddev {device} 32 {width} {height}"
    yield "d3drs set 22 1"
    yield "d3drs set 9 2"
    coordinates = " ".join(map(str, line))
    for viewport in ((0, 0, *backing), *viewports):
        yield f"d3dviewport 0 0 {width} {height}"
        yield "d3dclear 0x00020509"
        yield "d3dviewport " + " ".join(map(str, viewport))
        yield f"d3dline {colors} {coordinates}"
        yield "d3ddump"
    yield "end"


def expect(lines, expected, context):
    actual = next(lines, None)
    if actual != expected:
        raise ValueError(f"{context}: expected {expected!r}, got {actual!r}")


def read_frame(lines, context, backing=BACKING):
    width, height = backing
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


def compare_frame(actual, expected, context):
    if actual != expected:
        changed = sorted(point for point in actual.keys() | expected.keys()
                         if actual.get(point) != expected.get(point))
        raise ValueError(f"{context}: unexpected pixel changes at {changed}")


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

    color_cases = []
    for device, vertical, reverse, near_offset in product(
        ("rgb", "mmx"), (False, True), (False, True), (-2, -1, 0),
    ):
        far, near = 16777207, -65536 + near_offset
        endpoints = ((100, far), (100, near)) if vertical else ((far, 100), (near, 100))
        colors = ("0xff03090b", "0xfff29172")
        if reverse:
            endpoints = endpoints[::-1]
            colors = colors[::-1]
        viewports = tuple((2, 3, 7, w) if vertical else (3, 2, w, 7) for w in COLOR_WIDTHS)
        name = f"guard-viewport-color-{device}-{int(vertical)}-{int(reverse)}-{near_offset}"
        backing = (9, 72) if vertical else (72, 9)
        color_cases.append((name, viewports, near_offset == -1 and not reverse, backing))
        commands.extend(case(name, device, (*endpoints[0], *endpoints[1]), viewports, "/".join(colors), backing))

    diagonal_cases = []
    for device, reverse in product(("rgb", "mmx"), (False, True)):
        name = f"guard-viewport-diagonal-color-{device}-{int(reverse)}"
        line = DIAGONAL_LINE
        colors = DIAGONAL_COLORS
        views = DIAGONAL_VIEWPORTS
        if reverse:
            line = (*line[2:], *line[:2])
            colors = colors[::-1]
            views = views[::-1]
        diagonal_cases.append((name, reverse, views))
        commands.extend(case(name, device, line, views, "/".join(colors), DIAGONAL_BACKING))

    axis_phase_cases = []
    for device, (probe, line, colors, changes) in product(("rgb", "mmx"), AXIS_PHASE_PROBES):
        name = f"guard-viewport-axis-phase-{probe}-{device}"
        axis_phase_cases.append((name, changes))
        commands.extend(case(name, device, line, AXIS_PHASE_VIEWPORTS, colors, AXIS_PHASE_BACKING))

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
            compare_frame(actual, expected, context)
    for name, viewports, color_shift, backing in color_cases:
        expect(lines, f"case {name}", name)
        expect(lines, "d3d ok", name)
        expect(lines, "d3ddev ok", name)
        full = read_frame(lines, name, backing)
        if not full:
            raise ValueError(f"{name}: expected visible pixels on the full target")
        if color_shift and set(full.values()) != {COLOR_PROBE_FULL}:
            raise ValueError(f"{name}: unexpected full-target color {set(full.values())}")
        for width, viewport in zip(COLOR_WIDTHS, viewports, strict=True):
            context = f"{name}, viewport {viewport}"
            actual = read_frame(lines, context, backing)
            expected = {point: color for point, color in full.items() if inside(viewport, point)}
            if len(expected) != width:
                raise ValueError(f"{context}: expected a pixel at all {width} positions")
            # With the negative endpoint one subpixel beyond the guard plane,
            # a power-of-two viewport extent can change the sampled color.
            if color_shift and (width & (width - 1)) == 0:
                expected = dict.fromkeys(expected, COLOR_PROBE_POWER_OF_TWO)
            compare_frame(actual, expected, context)
    for name, reverse, viewports in diagonal_cases:
        expect(lines, f"case {name}", name)
        expect(lines, "d3d ok", name)
        expect(lines, "d3ddev ok", name)
        full = read_frame(lines, name, DIAGONAL_BACKING)
        probe = (6, 6)
        if full.get(probe) != "5a8ed800":
            raise ValueError(f"{name}: unexpected full-target diagonal color {full.get(probe)!r}")
        for viewport in viewports:
            context = f"{name}, viewport {viewport}"
            actual = read_frame(lines, context, DIAGONAL_BACKING)
            expected_pixels = {point for point in full if inside(viewport, point)}
            if actual.keys() != expected_pixels:
                raise ValueError(f"{context}: unexpected diagonal coverage")
            # Probe one shared pixel so viewport changes are not confused with
            # a different position along the gradient.
            color = "598ed800" if not reverse and viewport in DIAGONAL_COLOR_SHIFTS else "5a8ed800"
            if actual.get(probe) != color:
                raise ValueError(f"{context}: expected {color}, got {actual.get(probe)!r}")

    for name, changes in axis_phase_cases:
        expect(lines, f"case {name}", name)
        expect(lines, "d3d ok", name)
        expect(lines, "d3ddev ok", name)
        full = read_frame(lines, name, AXIS_PHASE_BACKING)
        if not full:
            raise ValueError(f"{name}: expected visible pixels on the full target")
        for viewport in AXIS_PHASE_VIEWPORTS:
            context = f"{name}, viewport {viewport}"
            actual = read_frame(lines, context, AXIS_PHASE_BACKING)
            expected = {point: color for point, color in full.items() if inside(viewport, point)}
            for point, color in changes.get(viewport, {}).items():
                if color is None:
                    if expected.pop(point, None) is None:
                        raise ValueError(f"{context}: expected the full-target pixel at {point}")
                else:
                    expected[point] = color
            compare_frame(actual, expected, context)

    expect(lines, "done", "end")
    expect(lines, None, "end")
    count = (len(cases) * len(VIEWPORTS) + len(color_cases) * len(COLOR_WIDTHS)
             + len(diagonal_cases) * len(DIAGONAL_VIEWPORTS)
             + len(axis_phase_cases) * len(AXIS_PHASE_VIEWPORTS))
    print(f"Verified {count} inset Direct3D 7 guard-band line draws.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]) / "kikizake_d3d7-32.exe")
