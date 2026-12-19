"""Measure separate copy/general mono masks on frozen training and holdout colors."""

from pathlib import Path
import itertools
import re
import subprocess
import sys
import tempfile

ORIGINAL = "rop3-1-pattern"
ROW = re.compile(r"[0-9a-f]{4}")

# Do not add known failing colors to training. Sort the combinations by a
# stable permutation fixed before any measurement. Both sets share all levels.
LEVELS = ([12, 52, 92, 132, 172, 212], [15, 55, 95, 135, 175, 215], [19, 59, 99, 139, 179, 219])
colors = list(itertools.product(*LEVELS))
samples = [colors[(37 + 101 * i) % len(colors)] for i in range(128)]
assert len(set(samples)) == 128
assert all(set(r[c] for r in samples[:64]) == set(LEVELS[c]) for c in range(3))
BASELINES = {"black": (0, 0, 0), "white": (255, 255, 255), "phase": (173, 90, 182)}


def case(name, rgb, copy):
    r, g, b = rgb
    texel = f"{b:02x}{g:02x}{r:02x}46"
    draw = [f"patblt 0 {x} {y} 1 1 0x00f00021" if copy
            else f"bitblt 0 {x} {y} 1 1 1 {x} {y} 0x006b0000"
            for y in range(8) for x in range(16)]
    return "\n".join((
        f"case {name}", "dib 0 16 8 1", "dib 1 16 8 1", "dib 2 8 8 32",
        *(f"poke 2 {x} {y} {texel}" for y in range(8) for x in range(8)),
        "brush 0 dib 2", "patblt 0 0 0 16 8 0x00000042",
        "patblt 1 0 0 16 8 0x00000042", *draw, "dump 0", "end", "",
    ))


def mask(lines, copy):
    if lines[:130] != ["ret 1"] * 130 or lines[130] != "px 0 16 8 1":
        raise ValueError("not all isolated native operations succeeded")
    rows = lines[131:]
    if len(rows) != 8 or not all(ROW.fullmatch(row) and row[:2] == row[2:] for row in rows):
        raise ValueError("unexpected payload or non-identical tile repetitions")
    value = int("".join(r[:2] for r in rows), 16)
    return value if copy else value ^ ((1 << 64) - 1)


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
    archive = split(Path(f"golden/gdi-{bits}/stdout.txt").read_text(encoding="ascii"), "gdi")[ORIGINAL]
    if archive[archive.index("px 0 16 16 1") + 7] != "305b":
        raise ValueError("archive anchor changed")
    all_cases = Path("cases/gdi.txt").read_text(encoding="ascii").splitlines()
    i = all_cases.index(f"case {ORIGINAL}")
    original = "\n".join(all_cases[i:all_cases.index("end", i) + 1]) + "\n"
    selections = dict(BASELINES) | {f"{'train' if i < 64 else 'holdout'}-{i}": rgb
                                   for i, rgb in enumerate(samples)}
    planned = {f"{name}-{side}": (name, rgb, side == "copy")
               for name, rgb in selections.items() for side in ("copy", "general")}
    with tempfile.TemporaryDirectory() as scratch:
        fixture = Path(scratch) / "mono.txt"
        fixture.write_text(original + "".join(case(k, rgb, copy)
                                              for k, (_, rgb, copy) in planned.items()), encoding="ascii")
        ran = subprocess.run([str(Path(exe).resolve()), str(fixture)], capture_output=True,
                             timeout=30, check=True)
    if ran.stderr or len(ran.stdout) > 500_000:
        raise ValueError("unexpected executor output")
    rows = split(ran.stdout.decode("ascii"), "path")
    if rows.pop(ORIGINAL) != archive or rows.keys() != planned.keys():
        raise ValueError("archive control or observed case set changed")

    data = {key: mask(rows[key], copy) for key, (_, _, copy) in planned.items()}
    for side, phase in (("copy", 1), ("general", 0)):
        if data[f"black-{side}"] != 0 or data[f"white-{side}"] != (1 << 64) - 1:
            raise ValueError("black/white controls failed")
        # Rank 25 (x=3,y=6); a uniform surrounding tile must not switch the
        # behavior from the previous localized-color experiment.
        if (data[f"phase-{side}"] >> (63 - (6 * 8 + 3))) & 1 != phase:
            raise ValueError("uniform tile does not reproduce the measured colored control")
    print(f"mono_masks_control {bits} archive_exact 305b")
    for key, (r, g, b) in selections.items():
        print(f"mono_masks {bits} {key} {r} {g} {b} {data[f'{key}-copy']:016x} {data[f'{key}-general']:016x}")


if __name__ == "__main__":
    main()
