"""Check Direct2D linear gradient sampling after clipping and integer translation."""

from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory


SIZE = 20
CLIP = (0, 0, 14, 12)
ORIGINS = ((0, 0), (4, 0), (0, 4))
# Each sample gives x, y and BGRA at the three device origins.
PROBES = (
    ("clamp", (.5, 2, 1, 0, -.25, -.25),
     "22 clamp 1 0 1 2 3 0 236 176 203 201 .375 85 120 220 255 1 240 61 175 255 .84375 1 0 0 1 .25 -.25",
     ((1, 1, "a24699d7", "a24799d7", "a24799d7"), (2, 2, "9737c1d7", "9737c0d7", "9737c0d7"))),
    ("clamp-opaque", (-.25, 1, 1, 0, 0, .375),
     "22 clamp 1 0 1 2 3 0 68 186 80 201 .375 85 120 220 255 1 240 61 175 255",
     ((1, 1, "bb4ec3ff", "bc4ec3ff", "bc4ec3ff"), (1, 3, "b242e2ff", "b342e2ff", "b342e2ff"))),
    ("wrap", (.25, 2, 4, 0, .375, 0),
     "10 wrap 1 0 1 2 3 0 132 146 29 255 .375 85 120 220 255 1 240 61 175 255 .625 1 0 0 1 .25 -.25",
     ((1, 6, "5f55489f", "5f55489f", "5e55489f"), (8, 4, "41584e9f", "42584e9f", "41584e9f"))),
    ("mirror", (.25, 2, 4, 0, .375, 0),
     "10 mirror 1 0 1 2 3 0 132 146 29 255 .375 85 120 220 255 1 240 61 175 255 .625 1 0 0 1 .25 -.25",
     ((9, 2, "78377e9f", "79377e9f", "78377e9f"), (10, 3, "7d3d709f", "7d3d6f9f", "7d3d709f"))),
)


# The opacity can expose the phase difference in another channel or round it away.
OPACITY_CONTROLS = (
    ("clamp", "1", ((1, 1, "bf53b5ff", "bf53b5ff", "bf53b5ff"),)),
    ("clamp", ".9375", ((1, 1, "b44eabef", "b44eaaef", "b44eaaef"),)),
    ("wrap", "1", ((1, 6, "978772ff", "978772ff", "978772ff"),)),
    ("wrap", ".9375", ((1, 6, "8e7f6bef", "8e7f6bef", "8e7f6cef"),)),
    ("mirror", "1", ((9, 2, "c057c9ff", "c057c9ff", "c057c9ff"),)),
    ("mirror", ".9375", ((9, 2, "b552bdef", "b552bdef", "b552bdef"),)),
)


def probes_with_opacity_controls():
    yield from PROBES
    gradients = {name: (matrix, gradient) for name, matrix, gradient, _ in PROBES}
    for name, opacity, samples in OPACITY_CONTROLS:
        matrix, gradient = gradients[name]
        fields = gradient.split()
        fields[7 + 5 * int(fields[6])] = opacity
        yield f"{name}-opacity-{opacity}", matrix, " ".join(fields), samples


def frame(name, aa, matrix, gradient, origin, mode):
    a, b, c, d, tx, ty = matrix
    dx, dy = origin
    det = a * d - b * c
    if mode in ("brush", "endpoints"):
        # Carry the same device translation in the authored gradient instead.
        sx, sy = (d * dx - c * dy) / det, (-b * dx + a * dy) / det
        dx, dy = 0, 0
        fields = gradient.split()
        if mode == "brush":
            if len(fields) == 7 + 5 * int(fields[6]):
                fields.extend("1 1 0 0 1 0 0".split())
            fields[-2] = f"{float(fields[-2]) + sx:.9g}"
            fields[-1] = f"{float(fields[-1]) + sy:.9g}"
        else:
            for index, delta in ((2, sx), (3, sy), (4, sx), (5, sy)):
                fields[index] = f"{float(fields[index]) + delta:.9g}"
        gradient = " ".join(fields)
    yield f"case {name}"
    yield f"d2target {SIZE} {SIZE}"
    yield f"d2aa {aa}"
    yield "d2clear 0 0 0 0"
    if mode == "clip":
        yield f"d2clip {' '.join(map(str, CLIP))} aliased"
    yield f"d2xform {a} {b} {c} {d} {tx + dx} {ty + dy}"
    if mode == "geometry":
        def author(px, py):
            x, y = px - tx, py - ty
            return f"{(d * x - c * y) / det:.9g} {(-b * x + a * y) / det:.9g}"

        l, t, r, bottom = CLIP
        vertices = " ".join(author(x, y) for x, y in ((l, t), (r, t), (r, bottom), (l, bottom)))
        yield f"d2path 0 alt m {vertices} z"
        yield f"d2gradg 0 lin {gradient}"
    else:
        yield f"d2grad -32 -32 32 32 lin {gradient}"
    if mode == "clip":
        yield "d2unclip"
    yield "d2read"
    yield "end"


def check(output, expected, probes, arch):
    lines = iter(output.splitlines())
    if next(lines, None) != "kikizake d2dgradientmap":
        raise ValueError(f"x{arch}: missing linear gradient header")
    frames = {}
    for name, geometry in expected:
        headers = [f"case {name}", "target 00000000"]
        if geometry:
            headers.append("path 00000000 00000000")
        headers.extend(("end 00000000", f"px 0 {SIZE} {SIZE} 32"))
        for header in headers:
            got = next(lines, None)
            if got != header:
                raise ValueError(f"x{arch} {name}: expected {header!r}, got {got!r}")
        frame_rows = []
        for _ in range(SIZE):
            row = next(lines, "")
            if not re.fullmatch(r"[0-9a-f]{160}", row):
                raise ValueError(f"x{arch} {name}: invalid BGRA row")
            frame_rows.append(re.findall(".{8}", row))
        frames[name] = frame_rows
    if next(lines, None) != "done" or next(lines, None) is not None:
        raise ValueError(f"x{arch}: incomplete or unexpected output")

    l, t, r, b = CLIP
    for probe, _, _, samples in probes:
        for aa in ("aliased", "per"):
            stem = f"{probe}-{aa}"
            base = frames[f"{stem}-origin-0"]
            for mode in ("clip", "geometry"):
                clipped = frames[f"{stem}-{mode}"]
                for y in range(t, b):
                    if base[y][l:r] != clipped[y][l:r]:
                        raise ValueError(f"x{arch} {stem}: {mode} changed the sample phase on row {y}")
            for i, (dx, dy) in enumerate(ORIGINS):
                translated = frames[f"{stem}-origin-{i}"]
                if i != 0:
                    for mode in ("brush", "endpoints"):
                        if translated != frames[f"{stem}-{mode}-{i}"]:
                            raise ValueError(f"x{arch} {stem}: origin {i} differs for {mode} translation")
                for x, y, *colors in samples:
                    observed = translated[y + dy][x + dx]
                    if observed != colors[i]:
                        raise ValueError(f"x{arch} {stem} origin {i} pixel ({x}, {y}): expected {colors[i]}, got {observed}")


def main():
    executors = Path(sys.argv[1])
    inputs = []
    expected = []
    probes = tuple(probes_with_opacity_controls())
    for probe, matrix, gradient, _ in probes:
        for aa in ("aliased", "per"):
            stem = f"{probe}-{aa}"
            for i, origin in enumerate(ORIGINS):
                name = f"{stem}-origin-{i}"
                expected.append((name, False))
                inputs.extend(frame(name, aa, matrix, gradient, origin, "target"))
                if i != 0:
                    for mode in ("brush", "endpoints"):
                        moved = f"{stem}-{mode}-{i}"
                        expected.append((moved, False))
                        inputs.extend(frame(moved, aa, matrix, gradient, origin, mode))
            for mode in ("clip", "geometry"):
                name = f"{stem}-{mode}"
                expected.append((name, mode == "geometry"))
                inputs.extend(frame(name, aa, matrix, gradient, ORIGINS[0], mode))
    with TemporaryDirectory() as tmp:
        source = Path(tmp) / "linear-span-phase.txt"
        source.write_bytes(("\n".join(inputs) + "\n").encode("ascii"))
        for arch in (32, 64):
            exe = executors / f"kikizake_d2dgradientmap-{arch}.exe"
            result = subprocess.check_output([exe, source], encoding="ascii", timeout=30)
            check(result, expected, probes, arch)
            print(f"Direct2D Windows x{arch}: {len(expected)} linear gradient phase draws passed")


if __name__ == "__main__":
    main()
