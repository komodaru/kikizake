"""Verify the point figures emitted by Direct2D winding intersections."""

from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory


# Each coordinate pair in the expected sink output contains binary32 words.
PROBES = (
    ("single-covered",
     (
         ((4, 5), (4, 21), (-3, 1)),
         ((4, 5), (-10, -3), (0, -2)),
         ((4, 5), (11, 9), (0, 12)),
         ((4, 5), (16, -16), (4, 13)),
     ),
     (
         ((4, 5), (12, 19), (0, 12)),
     ),
     {
         "base": (('40800000', '412e8ba3'),),
         "swap": (('40800000', '412e8ba3'),),
         "reverse-a": (),
         "reverse-b": (),
         "reverse-both": (),
         "reflect-x": (),
         "alternate": (),
     }),
    ("swap-sensitive",
     (
         ((-2, -6), (-6, 1), (-2, -14)),
         ((-2, -6), (6, -6), (-9, -2)),
         ((-2, -6), (-23, 6), (-10, -6)),
     ),
     (
         ((-2, -6), (-14, 15), (-9, -10)),
     ),
     {
         "base": (('c0908a11', 'c091fa3f'),),
         "swap": (),
         "cycle-a": (),
         "reverse-a": (('c0908a11', 'c091fa3f'),),
         "reverse-b": (),
         "reflect-y": (),
         "alternate": (),
     }),
    ("two-crossings",
     (
         ((-1, -3), (31, 53), (-1, 29)),
         ((-1, -3), (-33, -3), (15, -31)),
         ((-1, -3), (83, -51), (15, 25)),
         ((-1, -3), (31, -3), (-1, 29)),
     ),
     (
         ((-1, -3), (83, 45), (-1, 29)),
         ((-1, -3), (55, -35), (27, 13)),
     ),
     {
         "base": (('419ae8ba', '410a2e8c'),),
         "swap": (('412a2e8c', '418ae8ba'),),
         "reverse-a": (),
         "reverse-both": (('412a2e8c', '418ae8ba'), ('419ae8ba', '410a2e8c')),
         "reverse-order-a": (('412a2e8c', '418ae8ba'),),
         "exchange-axes": (('410a2e8c', '419ae8ba'), ('418ae8ba', '412a2e8c')),
         "alternate": (),
     }),
    ("cyclic-order",
     (
         ((4, -4), (32, -20), (4, 28)),
         ((4, -4), (-28, 52), (-12, -32)),
         ((4, -4), (-52, -36), (32, -20)),
         ((4, -4), (-52, 28), (20, -32)),
     ),
     (
         ((4, -4), (4, 28), (-28, -4)),
         ((4, -4), (-24, -20), (20, -32)),
         ((4, -4), (-52, 28), (-24, -20)),
     ),
     {
         "base": (('c0ce1a09', 'c11f7527'),),
         "swap": (('c0ce1a09', 'c11f7527'),),
         "cycle-b": (),
         "reverse-a": (('c0ce1a09', 'c11f7527'),),
         "reverse-b": (('c0ce1a09', 'c11f7527'),),
         "reflect-x": (),
         "alternate": (),
     }),
)


def variant(left, right, name):
    xform = (1, 0, 0, 1)
    if name == "swap":
        left, right = right, left
    if name in ("reverse-a", "reverse-both"):
        left = tuple(fig[::-1] for fig in left)
    if name in ("reverse-b", "reverse-both"):
        right = tuple(fig[::-1] for fig in right)
    if name == "cycle-a":
        left = left[1:] + left[:1]
    if name == "cycle-b":
        right = right[1:] + right[:1]
    if name == "reverse-order-a":
        left = left[::-1]
    if name == "reflect-x":
        xform = (-1, 0, 0, 1)
    if name == "reflect-y":
        xform = (1, 0, 0, -1)
    if name == "exchange-axes":
        xform = (0, 1, 1, 0)
    return left, right, xform


def path(slot, figures, fill, xform):
    a, b, c, d = xform
    parts = [f"d2path {slot} {fill}"]
    for fig in figures:
        parts.append("m")
        for x, y in fig:
            parts.extend((str(a * x + b * y), str(c * x + d * y)))
        parts.append("z")
    return " ".join(parts)


def verify(executors):
    expected = {}
    commands = []
    for probe, left, right, variants in PROBES:
        for name, points in variants.items():
            tag = f"{probe}-{name}"
            expected[tag] = points
            a, b, xform = variant(left, right, name)
            fill = "alt" if name == "alternate" else "wind"
            commands.extend((f"case {tag}", path(0, a, fill, xform), path(1, b, fill, xform),
                             "d2combine 0 1 intersect", "end"))

    with TemporaryDirectory() as directory:
        tape = Path(directory) / "winding.txt"
        tape.write_text("\n".join(commands) + "\n", encoding="ascii")
        previous = None
        for arch in (32, 64):
            exe = executors / f"kikizake_d2dlimits-{arch}.exe"
            output = subprocess.check_output([exe, tape], encoding="ascii", timeout=30).splitlines()
            if len(output) != 2 + 4 * len(expected) or output[0] != "kikizake d2dlimits" or output[-1] != "done":
                raise ValueError(f"x{arch}: incomplete Direct2D winding output")
            if previous is not None and previous != output:
                raise ValueError("Windows x86 and x64 returned different winding outputs")
            previous = output
            for index, (tag, points) in enumerate(expected.items()):
                pos = 1 + 4 * index
                name, left, right, sink = output[pos:pos + 4]
                if name != f"case {tag}" or left != "path 00000000 00000000" or right != left:
                    raise ValueError(f"x{arch} {tag}: invalid input geometry")
                if not sink.startswith("combine F 0 B ") or not sink.endswith(" hr 00000000"):
                    raise ValueError(f"x{arch} {tag}: invalid intersection output")
                if not re.search(r" B [0-9a-f]{8} [0-9a-f]{8} 0 L ", sink):
                    raise ValueError(f"x{arch} {tag}: missing filled contour")
                actual = tuple(re.findall(r" B ([0-9a-f]{8}) ([0-9a-f]{8}) 1 E 0", sink))
                if actual != points:
                    raise ValueError(f"x{arch} {tag}: expected hollow points {points}, got {actual}")
            print(f"Verified {len(expected)} Direct2D winding intersections on Windows x{arch}.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
