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



# Equal sums are derived from the model; colors and actual output are independent native inputs/results.
RANKS = [[24,3,0,388760,[[0,0,0,0],[255,255,255,1066198],[173,90,182,414700],[86,119,218,387771],[227,62,86,387771],[29,140,221,388650],[191,77,140,388650],[158,89,182,388842],[185,92,92,388842],[107,134,104,389781],[212,83,35,389781],[80,140,143,393744],[170,113,29,393744],[77,122,230,397264],[215,41,209,397264],[47,158,116,397747],[233,29,191,397747],[215,50,188,398758],[206,86,68,398758],[83,152,92,403771],[212,74,113,403771],[120,120,120,374950],[121,121,121,384388],[122,122,122,387474],[123,123,123,391127],[124,124,124,396994],[125,125,125,399520],[126,126,126,403570]]],[25,3,6,405808,[[0,0,0,0],[255,255,255,1066198],[173,90,182,414700],[23,146,224,404811],[209,92,35,404811],[32,158,158,405697],[47,170,59,405697],[107,119,206,405910],[215,86,50,405910],[164,80,227,406809],[218,62,152,406809],[56,140,218,410809],[80,164,20,410809],[62,143,200,414306],[128,143,38,414306],[125,113,203,414801],[233,65,107,414801],[77,131,224,415815],[167,92,194,415815],[38,164,143,420811],[161,122,68,420811],[123,123,123,391127],[124,124,124,396994],[125,125,125,399520],[126,126,126,403570],[127,127,127,408938],[128,128,128,413626],[129,129,129,420673]]],[26,7,2,421643,[[0,0,0,0],[255,255,255,1066198],[173,90,182,414700],[119,128,164,420673],[206,92,86,420673],[20,155,203,421542],[149,125,95,421542],[65,152,164,421741],[95,155,65,421741],[50,158,158,422631],[230,59,155,422631],[41,173,95,426651],[221,80,107,426651],[125,128,164,430139],[218,83,110,430139],[26,152,233,430623],[155,98,218,430623],[23,164,179,431641],[161,125,80,431641],[26,164,182,436638],[29,185,56,436638],[127,127,127,408938],[128,128,128,413626],[129,129,129,420673],[130,130,130,424558],[131,131,131,425641],[132,132,132,432087],[133,133,133,439153]]]]
ROUTES = (
    ("pat-f0", "patblt", 0xF0, 0, 0),
    ("bit-6b", "bitblt", 0x6B, 0, 0),
    ("bit-94", "bitblt", 0x94, 0, 0),
)
INIT = ("0x00000042", "0x00ff0062")


def case(name, rgb, route, point):
    _, op, index, s, d = route
    x0, y = point
    r, g, b = rgb
    rop = "0x00f00021" if index == 0xF0 else f"0x{index << 16:08x}"
    calls = [f"{op} 0 {x} {y} 1 1" + (f" 1 {x} {y}" if op == "bitblt" else "") + " " + rop
             for x in (x0, x0 + 8)]
    return "\n".join((
        f"case {name}",
        "dib 0 16 16 1", "dib 1 16 16 1", "dib 2 8 8 32",
        "fill 2 2000455511", f"poke 2 {x0} {y} {b:02x}{g:02x}{r:02x}46",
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


def probe(lines, route, point):
    name, _, index, source, dest = route
    if len(lines) != 21 or lines[:4] != RETS:
        raise ValueError("expected successful resets and both " + name + " blits")
    rows = parse_dump(lines, 4)
    x0, sample_y = point
    coordinates = (x0, x0 + 8)
    sample_mask = sum(1 << (15 - x) for x in coordinates)
    filled = 0xffff if dest else 0
    for y, row in enumerate(rows):
        keep = ~(sample_mask if y == sample_y else 0)
        if (row & keep) != (filled & keep):
            raise ValueError("unexpected writes outside sampled pixels")
    result = tuple((rows[sample_y] >> (15 - x)) & 1 for x in coordinates)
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
    variants_all = {f"r{rank}-c{number}-{route[0]}": (rgb_sum[:3], route, (x, y), rgb_sum[3])
                    for rank, x, y, threshold, colors in RANKS
                    for number, rgb_sum in enumerate(colors) for route in ROUTES}
    with tempfile.TemporaryDirectory() as work:
        fixture = Path(work) / "mono.txt"
        fixture.write_text(original + "".join(case(k, rgb, route, point) for k, (rgb, route, point, _sum) in variants_all.items()), encoding="ascii")
        ran = subprocess.run([str(Path(exe).resolve()), str(fixture)],
                             capture_output=True, check=True, timeout=20)
    if ran.stderr or len(ran.stdout) > 130_000:
        raise ValueError("unexpected Windows executor output")
    rows = split(ran.stdout.decode("ascii"), "path")
    if rows.pop(ORIGINAL) != reference_rows or rows.keys() != variants_all.keys():
        raise ValueError("original native control or measurement set did not match")
    measured = {name: probe(lines, *variants_all[name][1:3]) for name, lines in rows.items()}
    for rank, _, _, _, _colors in RANKS:
        for route in ROUTES:
            name = route[0]
            for index, expected in ((0, (0, 0)), (1, (1, 1))):
                _, p = measured[f"r{rank}-c{index}-{name}"]
                if p != expected:
                    raise ValueError(f"{rank} {name} has inconsistent black/white controls")
    print(f"mono_rank_control {bits} archive_exact 305b")
    for k, (raw, pattern) in measured.items():
        rgb, _, _, value = variants_all[k]
        print(f"mono_rank {bits} {k} rgb={tuple(rgb)} model_sum={value} bits={raw} effective_pattern={pattern}")


if __name__ == "__main__":
    main()
