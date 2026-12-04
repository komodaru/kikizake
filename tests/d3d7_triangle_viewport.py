"""Compare Direct3D 7 software RGB triangle draws across viewport placements."""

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


def read_case(lines, name, width, height, left, top, backing_width, backing_height):
    def expect(expected):
        actual = next(lines, None)
        if actual != expected:
            raise ValueError(f"{name}: expected {expected!r}, got {actual!r}")

    expect(f"case {name}")
    expect("d3d ok")
    expect("d3ddev ok")
    masks = []
    for index, _ in enumerate(DRAWS):
        expect("d3dviewport ok")
        expect("d3dviewport ok")
        expect(f"dd rt {backing_width} {backing_height} 32")
        covered = set()
        for y in range(backing_height):
            row = next(lines, "")
            if len(row) != 8 * backing_width:
                raise ValueError(f"{name}, draw {index}: invalid row {y}")
            for x in range(backing_width):
                pixel = row[8 * x:8 * (x + 1)]
                if pixel == CLEAR:
                    continue
                if pixel != COLOR or not (left <= x < left + width and top <= y < top + height):
                    raise ValueError(f"{name}, draw {index}: unexpected pixel {pixel} at ({x}, {y})")
                covered.add((x - left, y - top))
        masks.append(covered)
    return masks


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

    with TemporaryDirectory() as directory:
        source = Path(directory) / "triangles.txt"
        source.write_text("\n".join(commands) + "\n", encoding="ascii")
        result = subprocess.run([executor, source], check=True, capture_output=True, text=True, timeout=120)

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
    if next(lines, None) != "done" or next(lines, None) is not None:
        raise ValueError("Unexpected end of Direct3D 7 output")
    total = len(sizes) * (len(PLACEMENTS) - 1) * len(DRAWS)
    print(f"Verified {total} inset Direct3D 7 triangle draws across {len(sizes)} viewport sizes.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]) / "kikizake_d3d7-32.exe")
