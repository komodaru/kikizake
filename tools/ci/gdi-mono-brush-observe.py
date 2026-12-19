"""Measure monochrome DIB brush conversion through the stock Windows executor."""

from pathlib import Path
import re
import subprocess
import sys
import tempfile

# Seeds and target pixel extracted from cases/gdi.txt:rop3-1-pattern.
ORIGINAL = "rop3-1-pattern"
REFERENCE = (173, 90, 182)
COORDS = (3, 11)
Y = 6
RETS = ["ret 1"] * 4
ROW = re.compile(r"[0-9a-f]{4}")


def variants():
    yield "black", (0, 0, 0)
    yield "white", (255, 255, 255)
    yield "sample", REFERENCE
    for i, channel in enumerate("rgb"):
        for delta in (-16, -8, -4, -1, 1, 4, 8, 16):
            sample = list(REFERENCE)
            sample[i] += delta
            yield f"{channel}{delta:+}", tuple(sample)


def case(name, rgb):
    r, g, b = rgb
    return "\n".join((
        f"case {name}",
        "dib 0 16 16 1", "dib 1 16 16 1", "dib 2 8 8 32",
        "fill 2 2000455511", f"poke 2 3 6 {b:02x}{g:02x}{r:02x}46",
        "brush 0 dib 2",
        "patblt 0 0 0 16 16 0x00000042",
        "patblt 1 0 0 16 16 0x00000042",
        "patblt 0 3 6 1 1 0x00f00021",
        "patblt 0 11 6 1 1 0x00f00021",
        "dump 0",
        "patblt 0 0 0 16 16 0x00000042",
        "bitblt 0 3 6 1 1 1 3 6 0x006b0000",
        "bitblt 0 11 6 1 1 1 11 6 0x006b0000",
        "dump 0", "end", "",
    ))


def parse_dump(lines, start):
    if lines[start] != "px 0 16 16 1":
        raise ValueError("wrong dump header")
    data = lines[start + 1:start + 17]
    if len(data) != 16 or not all(ROW.fullmatch(row) for row in data):
        raise ValueError("invalid monochrome rows")
    return [int(row, 16) for row in data]


def probe(lines):
    if len(lines) != 41 or lines[:4] != RETS or lines[21:24] != RETS[:3]:
        raise ValueError("expected two successful operations per path plus resets")
    parts = (parse_dump(lines, 4), parse_dump(lines, 24))
    sample_mask = sum(1 << (15 - x) for x in COORDS)
    for rows in parts:
        if any(row & ~(sample_mask if y == Y else 0) for y, row in enumerate(rows)):
            raise ValueError("unexpected writes outside the two sampled pixels")
    return tuple(tuple((rows[Y] >> (15 - x)) & 1 for x in COORDS) for rows in parts)


def split(raw, suite):
    out = {}
    current = None
    lines = raw.splitlines()
    if len(lines) < 3 or lines[0] != f"kikizake {suite}" or lines[-1] != "done":
        raise ValueError("executor did not complete")
    for line in lines[1:-1]:
        if line.startswith("case "):
            current = line[5:]
            if current in out:
                raise ValueError("duplicate case")
            out[current] = []
        elif current is None:
            raise ValueError("unexpected output")
        else:
            out[current].append(line)
    return out


def main():
    exe, bits = sys.argv[1:]
    if bits not in ("32", "64"):
        raise ValueError("expected Windows x86/x64")
    archived = Path(f"golden/gdi-{bits}/stdout.txt").read_text(encoding="ascii")
    reference_rows = split(archived, "gdi")[ORIGINAL]
    first = reference_rows.index("px 0 16 16 1")
    if parse_dump(reference_rows, first)[Y] != 0x305b:
        raise ValueError("archived control no longer matches the measured case")
    all_cases = Path("cases/gdi.txt").read_text(encoding="ascii").splitlines()
    i = all_cases.index(f"case {ORIGINAL}")
    original = "\n".join(all_cases[i:all_cases.index("end", i) + 1]) + "\n"
    variants_all = dict(variants())
    with tempfile.TemporaryDirectory() as work:
        fixture = Path(work) / "mono.txt"
        fixture.write_text(original + "".join(case(k, rgb) for k, rgb in variants_all.items()), encoding="ascii")
        ran = subprocess.run([str(Path(exe).resolve()), str(fixture)],
                             capture_output=True, check=True, timeout=20)
    if ran.stderr or len(ran.stdout) > 32_000:
        raise ValueError("unexpected Windows executor output")
    rows = split(ran.stdout.decode("ascii"), "path")
    if rows.pop(ORIGINAL) != reference_rows or rows.keys() != variants_all.keys():
        raise ValueError("original native control or measurement set did not match")
    measured = {name: probe(lines) for name, lines in rows.items()}
    if measured["black"] != ((0, 0), (1, 1)) or measured["white"] != ((1, 1), (0, 0)):
        raise ValueError("native black/white and ROP truth controls disagreed")
    print(f"mono_brush_control {bits} archive_exact 305b")
    for k, (copy, rop) in measured.items():
        print(f"mono_brush {bits} {k} {variants_all[k]} copy={copy} rop={rop}")


if __name__ == "__main__":
    main()
