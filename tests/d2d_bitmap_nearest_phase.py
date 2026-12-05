"""Record Direct2D nearest texel choices at mixed-axis sample boundaries."""

from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

ORIGINS = ((0, 0), (4, 0), (0, 4))
# Bitmap size, device sample, affine transform, and texel indices at each origin.
# The two lists record shear in the target and shear in the bitmap brush.
PROBES = (
    ("x-power-of-two", (8, 3), (1, 4), (.5, -.25, .75, 1.5, -.1875, 3.625), (1, 2, 2), (2, 2, 2)),
    ("x-other-width", (5, 8), (1, 1), (1.5, .25, -.5, .75, -1, .25), (6, 7, 1), (7, 2, 7)),
    ("y-other-width", (3, 5), (3, 6), (.75, .5, -.25, 1.25, 2.5, 3), (5, 4, 5), (8, 8, 8)),
    ("y-power-of-two", (4, 5), (6, 4), (.75, 1.25, -1, .75, 7.0625, -1.8125), (11, 15, 11), (15, 15, 11)),
)


# Within each sweep only one transform component changes. The steps are
# expressed in units that keep every authored translation exact in binary32.
# Each step records the target-shear and brush-shear texel indices.
SWEEPS = (
    ("x-sweep", (4, 4), (1, 5), (-1, .25, .5, 1, 2, 4.25), 4, 2**-23,
     ((-8, 0, 0), (-3, 1, 0), (-2, 0, 0), (-1, 1, 0), (0, 0, 0), (2, 1, 1), (6, 1, 1))),
    ("y-sweep", (3, 4), (1, 10), (1, .25, .5, 1, 0, 9.25), 5, 2**-20,
     ((3, 3, 1), (2, 1, 1), (1, 4, 1), (0, 3, 3), (-1, 0, 3), (-2, 3, 3), (-3, 0, 3))),
)


def bitmap_palette(w, h):
    palette = [f"{(17 + 29*i) % 256:02x}{(69 + 97*i) % 256:02x}{(47 + 37*i) % 256:02x}ff"
               for i in range(w * h)]
    return f"d2bmp 0 {w} {h} {''.join(palette)}", palette


def words(values):
    return " ".join(map(str, values))


def factorizations(matrix):
    a, b, c, d, tx, ty = matrix
    yield "scaled-axes", (2, 0, 0, .5, 0, 0), (a / 2, b * 2, c / 2, d * 2, tx / 2, ty * 2), False
    yield "exchanged-axes", (0, 1, -1, 0, 0, 0), (b, -a, d, -c, ty, -tx), False
    for shear in (.5, 2**-12):
        label = "x-shear" if shear == .5 else "small-x-shear"
        yield label, (1, shear, 0, 1, 0, 0), (a, b - a * shear, c, d - c * shear, tx, ty - tx * shear), True
    yield "y-shear", (1, 0, .5, 1, 0, 0), (a - b * .5, b, c - d * .5, d, tx - ty * .5, ty), True


def frame(name, size, bitmap, transform, draw, clip):
    yield f"case {name}"
    yield f"d2target {size} {size}"
    yield "d2aa aliased"
    yield "d2clear 0 0 0 0"
    yield bitmap
    if clip:
        yield f"d2clip {words(clip)} aliased"
    yield f"d2xform {words(transform)}"
    yield draw
    if clip:
        yield "d2unclip"
    yield "d2read"
    yield "end"


def verify(executors):
    commands, expected = [], []
    for label, (w, h), (x, y), matrix, target_indices, brush_indices in PROBES:
        bitmap, palette = bitmap_palette(w, h)
        a, b, c, d, tx, ty = matrix
        determinant = a*d - b*c
        px, py = x + .5 - tx, y + .5 - ty
        u, v = (d*px - c*py) / determinant, (a*py - b*px) / determinant
        tight = (max(0, u - .75), max(0, v - .75), min(w, u + .75), min(h, v + .75))
        brush = f"d2bbrush 0 0 0 {w} {h} clamp clamp nearest"
        for i, (dx, dy) in enumerate(ORIGINS):
            moved = (a, b, c, d, tx + dx, ty + dy)
            identity = (1, 0, 0, 1, 0, 0)
            modes = [
                ("draw", 16, moved, f"d2drawbmp 0 0 0 {w} {h} 1 nearest", None, target_indices[i]),
                ("target", 16, moved, brush, None, target_indices[i]),
                ("smaller-shape", 16, moved, f"d2bbrush 0 {words(tight)} clamp clamp nearest", None, target_indices[i]),
                ("larger-target", 22, moved, brush, None, target_indices[i]),
                ("brush", 16, identity, f"d2bbrush 0 -20 -20 30 30 clamp clamp nearest {words(moved)}", None, brush_indices[i]),
                ("split", 16, (1, 0, 0, 1, dx, dy), f"d2bbrush 0 -20 -20 30 30 clamp clamp nearest {words(matrix)}", None, brush_indices[i]),
            ]
            for name, world, factor, shear in factorizations(moved):
                index = target_indices[i] if shear else brush_indices[i]
                modes.append((name, 16, world, f"d2bbrush 0 -32 -32 32 32 clamp clamp nearest {words(factor)}",
                              None, index))
            if not i:
                modes.append(("clip", 16, moved, brush, (x, y, x + 1, y + 1), target_indices[i]))
            for mode, size, transform, draw, clip, index in modes:
                name = f"nearest-{label}-{mode}-{i}"
                commands.extend(frame(name, size, bitmap, transform, draw, clip))
                expected.append((name, size, x + dx, y + dy, palette[index]))

    for label, (w, h), (x, y), matrix, axis, unit, samples in SWEEPS:
        bitmap, palette = bitmap_palette(w, h)
        for step, target_index, brush_index in samples:
            moved = list(matrix)
            moved[axis] += step * unit
            modes = (
                ("draw", moved, f"d2drawbmp 0 0 0 {w} {h} 1 nearest", None, target_index),
                ("clip", moved, "d2bbrush 0 -20 -20 30 30 clamp clamp nearest",
                 (x, y, x + 1, y + 1), target_index),
                ("brush", (1, 0, 0, 1, 0, 0),
                 f"d2bbrush 0 0 0 16 16 clamp clamp nearest {words(moved)}", None, brush_index),
            )
            for mode, transform, draw, clip, index in modes:
                name = f"nearest-{label}-{mode}-{step}"
                commands.extend(frame(name, 14, bitmap, transform, draw, clip))
                expected.append((name, 14, x, y, palette[index]))

    with TemporaryDirectory() as directory:
        source = Path(directory) / "nearest-phase.txt"
        source.write_bytes(("\n".join(commands) + "\n").encode("ascii"))
        for bits in (32, 64):
            exe = executors / f"kikizake_d2dlimits-{bits}.exe"
            result = subprocess.check_output([exe, source], encoding="ascii", timeout=45)
            lines = iter(result.splitlines())
            if next(lines, None) != "kikizake d2dlimits":
                raise ValueError(f"x{bits}: missing nearest phase header")
            for name, size, x, y, color in expected:
                headers = [f"case {name}", "target 00000000", "bmp 00000000",
                           "end 00000000", f"px 0 {size} {size} 32"]
                for header in headers:
                    actual = next(lines, None)
                    if actual != header:
                        raise ValueError(f"x{bits} {name}: expected {header!r}, got {actual!r}")
                rows = [next(lines, "") for _ in range(size)]
                if any(not re.fullmatch(rf"[0-9a-f]{{{8 * size}}}", row) for row in rows):
                    raise ValueError(f"x{bits} {name}: invalid bitmap readback")
                actual = rows[y][8*x:8*(x + 1)]
                if actual != color:
                    raise ValueError(f"x{bits} {name}: expected {color} at ({x}, {y}), got {actual}")
            if next(lines, None) != "done" or next(lines, None) is not None:
                raise ValueError(f"x{bits}: incomplete or unexpected output")
            print(f"Verified {len(expected)} DrawBitmap and bitmap brush nearest draws on Windows x{bits}.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))

