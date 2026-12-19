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



CASES = {
    "black": (0, 0, 0), "white": (255, 255, 255),
    "low": (165, 90, 182), "sample": REFERENCE, "high": (174, 90, 182),
}
ROUTES = (
    ("pat-f0", "patblt", 0xF0, 0, 0),
    ("bit-f0", "bitblt", 0xF0, 0, 0),
    ("bit-0f", "bitblt", 0x0F, 0, 0),
    ("bit-5a", "bitblt", 0x5A, 0, 0),
    ("bit-a5", "bitblt", 0xA5, 0, 0),
    ("bit-3c", "bitblt", 0x3C, 0, 0),
    ("bit-c3", "bitblt", 0xC3, 0, 0),
    ("bit-6b", "bitblt", 0x6B, 0, 0),
    ("bit-94", "bitblt", 0x94, 0, 0),
    ("bit-6b-s1", "bitblt", 0x6B, 1, 0),
    ("bit-6b-d1", "bitblt", 0x6B, 0, 1),
    ("bit-6b-s1d1", "bitblt", 0x6B, 1, 1),
)
INIT = ("0x00000042", "0x00ff0062")


def case(name, rgb, route):
    _, op, index, s, d = route
    r, g, b = rgb
    rop = "0x00f00021" if index == 0xF0 else f"0x{index << 16:08x}"
    calls = [f"{op} 0 {x} 6 1 1" + (f" 1 {x} 6" if op == "bitblt" else "") + " " + rop
             for x in COORDS]
    return "\n".join((
        f"case {name}",
        "dib 0 16 16 1", "dib 1 16 16 1", "dib 2 8 8 32",
        "fill 2 2000455511", f"poke 2 3 6 {b:02x}{g:02x}{r:02x}46",
        "brush 0 dib 2", f"patblt 0 0 0 16 16 {INIT[d]}",
        f"patblt 1 0 0 16 16 {INIT[s]}", *calls, "dump 0", "end", "",
    ))


def parse_dump(lines, start):
    if lines[start] != "px 0 16 16 1":
        raise ValueError("wrong dump header")
    data = lines[start + 1:start + 17]
    if len(data) != 16 or not all(ROW.fullmatch(row) for row in data):
        raise ValueError("invalid monochrome rows")
    return [int(row, 16) for row in data]


def probe(lines, route):
    name, _, index, source, dest = route
    if len(lines) != 21 or lines[:4] != RETS:
        raise ValueError("expected successful resets and both " + name + " blits")
    rows = parse_dump(lines, 4)
    sample_mask = sum(1 << (15 - x) for x in COORDS)
    filled = 0xffff if dest else 0
    for y, row in enumerate(rows):
        keep = ~(sample_mask if y == Y else 0)
        if (row & keep) != (filled & keep):
            raise ValueError("unexpected writes outside sampled pixels")
    result = tuple((rows[Y] >> (15 - x)) & 1 for x in COORDS)
    inputs = 2 * source + dest
    p0, p1 = ((index >> (inputs + 4 * bit)) & 1 for bit in range(2))
    if p0 == p1:
        if result != (p0, p0):
            raise ValueError("constant ROP truth control failed")
        return result, None
    return result, tuple(int(bit == p1) for bit in result)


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
    variants_all = {f"{color}-{route[0]}": (rgb, route)
                    for color, rgb in CASES.items() for route in ROUTES}
    with tempfile.TemporaryDirectory() as work:
        fixture = Path(work) / "mono.txt"
        fixture.write_text(original + "".join(case(k, rgb, route) for k, (rgb, route) in variants_all.items()), encoding="ascii")
        ran = subprocess.run([str(Path(exe).resolve()), str(fixture)],
                             capture_output=True, check=True, timeout=20)
    if ran.stderr or len(ran.stdout) > 40_000:
        raise ValueError("unexpected Windows executor output")
    rows = split(ran.stdout.decode("ascii"), "path")
    if rows.pop(ORIGINAL) != reference_rows or rows.keys() != variants_all.keys():
        raise ValueError("original native control or measurement set did not match")
    measured = {name: probe(lines, variants_all[name][1]) for name, lines in rows.items()}
    for route in ROUTES:
        name = route[0]
        for color, expected in (("black", (0, 0)), ("white", (1, 1))):
            _, p = measured[f"{color}-{name}"]
            if p is not None and p != expected:
                raise ValueError(f"{name} has inconsistent {color} controls")
    print(f"mono_rop_control {bits} archive_exact 305b")
    for k, (raw, pattern) in measured.items():
        print(f"mono_rop {bits} {k} bits={raw} effective_pattern={pattern}")


if __name__ == "__main__":
    main()
