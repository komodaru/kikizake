"""Verify both recorded HAL outcomes for very wide pretransformed D3D7 triangles."""

from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from typing import NamedTuple


class Draw(NamedTuple):
    tag: str
    device: str
    width: int
    height: int
    shade: int
    points: tuple[int, ...]
    hosted_rows: tuple[int, ...]


# Each mask is one pixel row, with its leftmost pixel in the most significant bit.
# Hosted rows came from the Windows Server 2025 CI runs of PRs #545 and #546.
# The local Windows hardware recordings have every pixel covered in all seven draws.
DRAWS = (
    Draw("hal-maximum-apex", "hal", 8, 7, 1,
         (-2147483648, -2147483648, 2147483647, -2147483648, 80, 2147483647),
         (1, 3, 7, 15, 15, 15, 15)),
    Draw("tnl-maximum-side", "tnl", 9, 8, 2,
         (-2147483648, -2147483648, 2147483647, 96, -2147483648, 2147483647),
         (16, 24, 28, 30, 15, 7, 3, 1)),
    Draw("hal-enclosed-single-pixel", "hal", 1, 1, 1,
         (-268435456, -268435456, 268435456, -268435456, 80, 268435456), (0,)),
    Draw("tnl-diagonal-margin", "tnl", 7, 8, 2,
         (-1073741824, -1073754112, 1073741824, 1073729536, -1073741824, 1073741824),
         (15,) * 8),
    Draw("hal-edge-single-pixel", "hal", 1, 1, 1,
         (-254758403, -184114916, 254758387, 184114856, -8, 268434402), (0,)),
    Draw("hal-sloped-edge", "hal", 5, 7, 1,
         (792449323, -1158909147, -142, 2147479986, -792449607, 1158909119),
         (0,) * 7),
    Draw("tnl-steep-edge", "tnl", 7, 29, 1,
         (1840790242, -1986274583, -1840791056, 1986274753, 2147479593, 2147480085),
         (112,) * 29),
)


def commands(draw):
    return (
        f"case {draw.tag}",
        "d3d 7",
        f"d3ddev {draw.device} 32 {draw.width} {draw.height}",
        "d3drs set 22 1",
        f"d3drs set 9 {draw.shade}",
        "d3dclear 0",
        "d3dtri 0xff74d116 " + " ".join(map(str, draw.points)),
        "d3ddump",
        "end",
    )


def expect(lines, expected):
    actual = next(lines, None)
    if actual != expected:
        raise ValueError(f"expected {expected!r}, got {actual!r}")


def read_draw(lines, draw):
    for header in (f"case {draw.tag}", "d3d ok", "d3ddev ok",
                   f"dd rt {draw.width} {draw.height} 32"):
        expect(lines, header)
    rows = []
    colors = {"16d17400": "1", "00000000": "0"}
    for y in range(draw.height):
        row = next(lines, "")
        if len(row) != 8 * draw.width:
            raise ValueError(f"{draw.tag} row {y}: invalid pixel row {row!r}")
        mask = ""
        for x in range(draw.width):
            pixel = row[8 * x:8 * (x + 1)]
            if pixel not in colors:
                raise ValueError(f"{draw.tag} pixel ({x}, {y}): unexpected color {pixel}")
            mask += colors[pixel]
        rows.append(int(mask, 2))
    return tuple(rows)


def verify_output(output):
    lines = iter(output.splitlines())
    expect(lines, "kikizake d3d7wide")
    observed = tuple(read_draw(lines, draw) for draw in DRAWS)
    expect(lines, "done")
    expect(lines, None)
    hosted = tuple(draw.hosted_rows for draw in DRAWS)
    hardware = tuple(((1 << draw.width) - 1,) * draw.height for draw in DRAWS)
    if observed == hosted:
        return "Windows Server 2025 CI recording"
    if observed == hardware:
        return "local Windows hardware recording"
    differences = []
    for draw, actual, server, local in zip(DRAWS, observed, hosted, hardware):
        differences.append(f"{draw.tag}: got {actual}, CI {server}, local {local}")
    raise ValueError("HAL coverage does not match a complete recorded run\n" + "\n".join(differences))


def verify(executors):
    with TemporaryDirectory() as directory:
        tape = Path(directory) / "hal-clip.txt"
        tape.write_text("\n".join(line for draw in DRAWS for line in commands(draw)) + "\n", encoding="ascii")
        exe = executors / "kikizake_d3d7wide-32.exe"
        output = subprocess.check_output([exe, tape], encoding="ascii", timeout=45)
    print(f"Verified {len(DRAWS)} Direct3D 7 HAL draws against the {verify_output(output)}.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
