"""Replay one top-edge cut on the x86 Windows Server 2025 HAL runner."""
from itertools import permutations
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

# fz10, Windows run 49210404894. Only the last vertex is outside, by 1/16 px.
POINTS = ((133, 111), (151, 32), (68, -9))
PALETTES = {
    "white": ("ffffff",) * 3,
    "mixed": ("816bdd", "0a7309", "cb4a12"),
    "basis": ("ff0000", "00ff00", "0000ff"),
}
SPANS = ((5, 6), (6, 8), (6, 10), (7, 10), (7, 9), (8, 9), (8, 9))
MIXED = '1850b200 2a589400 15606800 5058a200 3b607600 27684900 12701d00 62608400 4d685800 38702b00 88609200 73686600 99687400 c0688200'


def draws():
    for name, colors in PALETTES.items():
        for order in permutations(range(3)):
            tag = name + "-" + "".join(map(str, order))
            rgb = "/".join("0xff" + colors[i] for i in order)
            xy = " ".join(str(n) for i in order for n in POINTS[i])
            yield tag, f"d3dtri {rgb} {xy}"


def verify(executors):
    lines = []
    for tag, tri in draws():
        lines.extend((f"case {tag}", "d3d 7", "d3ddev hal 32 12 12",
                      "d3drs set 22 1", "d3dclear 0", tri, "d3ddump", "end"))
    with TemporaryDirectory() as directory:
        tape = Path(directory) / "clip-order.txt"
        tape.write_text("\n".join(lines) + "\n", encoding="ascii")
        command = [executors / "kikizake_d3d7shade-32.exe", tape]
        first = subprocess.check_output(command, timeout=45)
        for run in range(2, 31):
            if subprocess.check_output(command, timeout=45) != first:
                raise ValueError(f"unstable HAL output on run {run}")
    output = iter(first.decode("ascii").splitlines())

    def expect(line):
        actual = next(output, None)
        if actual != line:
            raise ValueError(f"expected {line!r}, got {actual!r}")

    expect("kikizake d3d7shade")
    for tag, _ in draws():
        for header in (f"case {tag}", "d3d ok", "d3ddev ok", "dd rt 12 12 32"):
            expect(header)
        samples = []
        for y in range(12):
            row = next(output, "")
            if len(row) != 96:
                raise ValueError(f"{tag} invalid row {y}")
            for x in range(12):
                pixel = row[8*x:8*x+8]
                covered = y < len(SPANS) and SPANS[y][0] <= x < SPANS[y][1]
                if covered != (pixel != "00000000"):
                    raise ValueError(f"{tag} coverage at ({x}, {y})")
                if covered:
                    samples.append(pixel)
        print(tag, " ".join(samples))
        if tag.startswith("white-") and samples != ["ffffff00"] * 14:
            raise ValueError(f"{tag} flat color mismatch")
        if tag == "mixed-012" and " ".join(samples) != MIXED:
            raise ValueError(f"{tag} differs from fz10")
    expect("done")
    expect(None)


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
