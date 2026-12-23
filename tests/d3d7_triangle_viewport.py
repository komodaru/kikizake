"""Compare Direct3D 7 software triangle draws across viewport placements."""

from itertools import permutations, product
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

CLEAR = "09050200"
COLOR = "16d17400"
TRIANGLES = (
    ((-18, 8), (42, 32), (72, 118)),
    ((16, -19), (77, 45), (5, 117)),
    ((11, 12), (95, 13), (51, 78)),
    ((34, 11), (93, 31), (75, 127)),
    ((-19, 88), (66, 40), (46, 127)),
)
PLACEMENTS = ((0, 0), (2, 3), (1, 1))
DRAWS = [order for triangle in TRIANGLES for order in permutations(triangle)]


WIRE_BACKING = (17, 16)
# Each inset lists the pixels removed from and added to the full-frame crop.
WIRE_SHAPES = (
    ("move", 14, ((2137134, -2067646), (-2136854, 2067960), (-146162, -2460733)), (
        ((0, 0, 16, 15), {(7, 12)}, {(7, 11)}),
        ((1, 1, 15, 14), set(), set()),
        ((0, 4, 17, 8), set(), set()),
    )),
    ("add", 24, ((789459, -1618280), (-789203, 1618542), (144, 122)), (
        ((0, 0, 16, 15), set(), set()),
        ((1, 1, 15, 14), set(), {(10, 3), (11, 1)}),
        ((0, 0, 16, 8), set(), {(10, 3), (11, 1)}),
        ((6, 2, 7, 12), set(), {(10, 3)}),
    )),
)

def viewport_case(name, width, height, left, top, backing_width, backing_height):
    yield f"case {name}"
    yield "d3d 7"
    yield f"d3ddev rgb 32 {backing_width} {backing_height}"
    yield "d3drs set 22 1"
    yield "d3drs set 9 1"
    for triangle in DRAWS:
        yield f"d3dviewport 0 0 {backing_width} {backing_height}"
        yield "d3dclear 0xff020509"
        yield f"d3dviewport {left} {top} {width} {height}"
        points = " ".join(f"{x + 16 * left} {y + 16 * top}" for x, y in triangle)
        yield f"d3dtri 0xff74d116 {points}"
        yield "d3ddump"
    yield "end"


def expect(lines, value, context):
    actual = next(lines, None)
    if actual != value:
        raise ValueError(f"{context}: expected {value!r}, got {actual!r}")


def inside(point, viewport):
    x, y = point
    left, top, width, height = viewport
    return left <= x < left + width and top <= y < top + height


def read_mask(lines, context, backing, viewport):
    width, height = backing
    expect(lines, "d3dviewport ok", context)
    expect(lines, f"dd rt {width} {height} 32", context)
    covered = set()
    for y in range(height):
        row = next(lines, "")
        if len(row) != 8 * width:
            raise ValueError(f"{context}: invalid row {y}")
        for x in range(width):
            pixel = row[8 * x:8 * (x + 1)]
            if pixel == CLEAR:
                continue
            if pixel != COLOR or not inside((x, y), viewport):
                raise ValueError(f"{context}: unexpected pixel {pixel} at ({x}, {y})")
            covered.add((x, y))
    return covered


def read_case(lines, name, width, height, left, top, backing_width, backing_height):
    expect(lines, f"case {name}", name)
    expect(lines, "d3d ok", name)
    expect(lines, "d3ddev ok", name)
    masks = []
    for index, _ in enumerate(DRAWS):
        context = f"{name}, draw {index}"
        expect(lines, "d3dviewport ok", context)
        mask = read_mask(lines, context, (backing_width, backing_height), (left, top, width, height))
        masks.append({(x - left, y - top) for x, y in mask})
    return masks


def wire_case(name, device, points, insets):
    width, height = WIRE_BACKING
    yield f"case {name}"
    yield "d3d 7"
    yield f"d3ddev {device} 32 {width} {height}"
    yield "d3drs set 22 1"
    yield "d3drs set 8 2"
    coords = " ".join(f"{x} {y}" for x, y in points)
    for x, y, w, h in ((0, 0, width, height), *(view for view, _, _ in insets)):
        yield "d3dclear 0xff020509"
        yield f"d3dviewport {x} {y} {w} {h}"
        yield f"d3dtri 0xff74d116 {coords}"
        yield "d3ddump"
    yield "end"


def verify_wires(lines, cases):
    for name, full_count, insets in cases:
        expect(lines, f"case {name}", name)
        expect(lines, "d3d ok", name)
        expect(lines, "d3ddev ok", name)
        full = read_mask(lines, name, WIRE_BACKING, (0, 0, *WIRE_BACKING))
        if len(full) != full_count:
            raise ValueError(f"{name}: expected {full_count} full-viewport pixels, got {len(full)}")
        for view, removed, added in insets:
            context = f"{name}, viewport {view}"
            cropped = {point for point in full if inside(point, view)}
            actual = read_mask(lines, context, WIRE_BACKING, view)
            if cropped - actual != removed or actual - cropped != added:
                raise ValueError(f"{context}: removed {cropped - actual}, added {actual - cropped}")


def executor_command(args):
    """Run the same probes against the native x86 runner or the Rust model."""
    if len(args) == 2 and args[0] == "--model":
        return [Path(args[1]).resolve(), "model", "d3d7"]
    if len(args) == 1:
        return [Path(args[0]) / "kikizake_d3d7-32.exe"]
    raise SystemExit("Expected a directory of executors or --model PATH")


def verify(executor):
    sizes = list(product((5, 7, 9), (5, 6, 8)))
    cases = []
    commands = []
    for width, height in sizes:
        for left, top in PLACEMENTS:
            backing = (14, 15) if (left, top) != (0, 0) else (width, height)
            name = f"tri-viewport-{width}x{height}-{left}-{top}"
            case = (name, width, height, left, top, *backing)
            cases.append(case)
            commands.extend(viewport_case(*case))

    wire_cases = []
    for device, (label, full_count, points, insets), reverse in product(("rgb", "mmx"), WIRE_SHAPES, (False, True)):
        name = f"wire-viewport-{label}-{device}-{int(reverse)}"
        wire_cases.append((name, full_count, insets))
        commands.extend(wire_case(name, device, points[::-1] if reverse else points, insets))

    with TemporaryDirectory() as directory:
        source = Path(directory) / "triangles.txt"
        source.write_text("\n".join(commands) + "\n", encoding="ascii")
        result = subprocess.run([*executor, source], check=True, capture_output=True, text=True, timeout=120)

    lines = iter(result.stdout.splitlines())
    if next(lines, None) != "kikizake d3d7":
        raise ValueError("Missing Direct3D 7 suite header")

    for start in range(0, len(cases), len(PLACEMENTS)):
        reference = read_case(lines, *cases[start])
        if any(not mask for mask in reference):
            raise ValueError(f"{cases[start][0]}: expected visible pixels for every triangle")
        for case in cases[start + 1:start + len(PLACEMENTS)]:
            actual = read_case(lines, *case)
            for index, (expected, mask) in enumerate(zip(reference, actual, strict=True)):
                if mask != expected:
                    raise ValueError(f"{case[0]}, draw {index}: coverage differs from the tight target")
    verify_wires(lines, wire_cases)
    if next(lines, None) != "done" or next(lines, None) is not None:
        raise ValueError("Unexpected end of Direct3D 7 output")
    total = len(sizes) * (len(PLACEMENTS) - 1) * len(DRAWS)
    wire_draws = sum(len(insets) for _, _, insets in wire_cases)
    print(f"Verified {total} solid and {wire_draws} wireframe inset Direct3D 7 draws.")


def capture_equal_top_order(executor):
    """Capture the six orders of the exact laws_dd failure without assuming equality."""
    triangle = ((74, 50), (171, 50), (0, 64))
    commands = []
    for order in permutations(range(3)):
        label = "".join(map(str, order))
        points = " ".join(f"{triangle[i][0]} {triangle[i][1]}" for i in order)
        commands.extend((
            f"case order_{label}", "d3d 7", "d3ddev rgb 32 10 8",
            "d3drs set 22 1", "d3dclear 0xff000000",
            f"d3dtri 0xff000001 {points}", "d3ddump", "end",
        ))
    with TemporaryDirectory() as directory:
        source = Path(directory) / "equal-top.txt"
        source.write_text("\n".join(commands) + "\n", encoding="ascii")
        result = subprocess.run([*executor, source], check=True, capture_output=True, text=True, timeout=30)
    lines = iter(result.stdout.splitlines())
    expect(lines, "kikizake d3d7", "equal-top order")
    for order in permutations(range(3)):
        label = "".join(map(str, order))
        expect(lines, f"case order_{label}", label)
        expect(lines, "d3d ok", label)
        expect(lines, "d3ddev ok", label)
        expect(lines, "dd rt 10 8 32", label)
        pixels = []
        for y in range(8):
            row = next(lines, "")
            if len(row) != 80:
                raise ValueError(f"{label}: invalid row {y}")
            for x in range(10):
                pixel = row[x * 8:x * 8 + 8]
                if pixel != "00000000":
                    pixels.append((x, y, pixel))
        # Measured on Windows x86 in workflow run 51279408855.
        expected = [(0, 4, "01000000")] if label in {"102", "120", "201"} else []
        if pixels != expected:
            raise ValueError(f"equal-top order {label}: expected {expected}, got {pixels}")
        print(f"equal-top order {label}: {pixels}")
    expect(lines, "done", "equal-top order")
    if next(lines, None) is not None:
        raise ValueError("Unexpected trailing equal-top order output")


if __name__ == "__main__":
    executor = executor_command(sys.argv[1:])
    capture_equal_top_order(executor)
    verify(executor)
