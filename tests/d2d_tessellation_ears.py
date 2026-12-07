"""Verify translation-sensitive ears in the Direct2D tessellation sink."""

from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory


# Each translation changes whether the sink emits the recorded near-collinear ear.
# The points are the sink coordinates, encoded as binary32 words.
PROBES = (
    ("alternate-crease", "alt", (
        ((8, -7), (8, 9), (0, -7)),
        ((8, -7), (-6, 1), (1, -11)),
        ((8, -7), (16, 7), (1, -3)),
    ), (16, 0), 7, True,
     (('3f800000', 'c0400000'), ('3fe38e39', 'c05c71c7'), ('c0c00000', '3f800000')),
     (('41880000', 'c0400000'), ('418e38e4', 'c05c71c7'), ('41200000', '3f800000'))),
    ("winding-crease", "wind", (
        ((8, -2), (-28, 61), (-4, -23)),
        ((8, -2), (8, 46), (-13, -14)),
        ((8, -2), (56, -2), (8, 22)),
    ), (0, 16), 8, False,
     (('41000000', 'c0000000'), ('c01aca6b', '4181dc47'), ('c1e00000', '42740000')),
     (('41000000', '41600000'), ('c01aca6b', '4200ee24'), ('c1e00000', '429a0000'))),
    ("opposite-crease", "wind", (
        ((3, 2), (11, 2), (-4, 6)),
        ((3, 2), (3, -14), (10, 6)),
        ((3, 2), (7, -5), (10, -2)),
    ), (0, 16), 10, True,
     (('40b1745d', '405d1746'), ('410ce0c8', '402576a2'), ('c0800000', '40c00000')),
     (('40b1745d', '419ba2e9'), ('410ce0c8', '4194aed4'), ('c0800000', '41b00000'))),
    ("shared-crease", "wind", (
        ((4, -5), (18, -13), (4, 11)),
        ((4, -5), (4, 27), (-4, -19)),
        ((4, -5), (12, 9), (-10, 3)),
        ((4, -5), (28, -47), (12, 9)),
    ), (16, 0), 8, True,
     (('3ea175e9', '40ba0660'), ('40c358ae', '40ec8c8d'), ('41400000', '41100000')),
     (('418285d8', '40ba0660'), ('41b0d62c', '40ec8c8d'), ('41e00000', '41100000'))),
)


def verify(executors):
    commands = []
    expected = []
    for name, fill, figures, offset, count, base_has_ear, ear, translated in PROBES:
        for suffix, (dx, dy), triangle, present in (
            ("base", (0, 0), ear, base_has_ear),
            ("translated", offset, translated, not base_has_ear),
        ):
            tag = f"{name}-{suffix}"
            path = f"d2path 0 {fill}"
            for fig in figures:
                path += " m " + " ".join(str(v) for x, y in fig for v in (x + dx, y + dy)) + " z"
            commands.extend((f"case {tag}", path, "d2tess 0", "end"))
            expected.append((tag, count, tuple(sorted(triangle)), present))

    with TemporaryDirectory() as directory:
        source = Path(directory) / "ears.txt"
        source.write_text("\n".join(commands) + "\n", encoding="ascii")
        previous = None
        for arch in (32, 64):
            exe = executors / f"kikizake_d2dlimits-{arch}.exe"
            output = subprocess.check_output([exe, source], encoding="ascii", timeout=30).splitlines()
            if len(output) != 2 + 3 * len(expected) or output[0] != "kikizake d2dlimits" or output[-1] != "done":
                raise ValueError(f"x{arch}: incomplete Direct2D tessellation output")
            if previous is not None and previous != output:
                raise ValueError("Windows x86 and x64 returned different triangles")
            previous = output

            for index, (tag, count, ear, present) in enumerate(expected):
                start = 1 + 3 * index
                name, path, sink = output[start:start + 3]
                if name != f"case {tag}" or path != "path 00000000 00000000":
                    raise ValueError(f"x{arch} {tag}: invalid input geometry")
                if not re.fullmatch(r"tess(?: T(?: [0-9a-f]{8}){6})+ hr 00000000", sink):
                    raise ValueError(f"x{arch} {tag}: invalid tessellation output")
                triangles = []
                for entry in sink.split(" T ")[1:]:
                    words = entry.split()[:6]
                    triangles.append(tuple(sorted(zip(words[::2], words[1::2]))))
                if len(triangles) != count or (ear in triangles) != present:
                    raise ValueError(f"x{arch} {tag}: unexpected triangle count or choice of ear")
            print(f"Verified {len(expected)} Direct2D tessellations on Windows x{arch}.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
