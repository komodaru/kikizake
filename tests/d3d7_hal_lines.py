"""Compare x86 HAL line coverage to Windows job 155992367959, pixel for pixel."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def verify(executors):
    fixture = Path(__file__).with_name("fixtures") / "d3d7_hal_lines.txt"
    lines = []
    expected = ["kikizake d3d7wide"]
    for case in fixture.read_text(encoding="ascii").splitlines():
        name, x0, y0, x1, y1, first, *rows = case.split()
        masks = [0] * int(first) + [int(row, 16) for row in rows]
        if not rows or len(masks) > 36 or any(mask >> 40 for mask in masks):
            raise ValueError(f"{name} invalid row masks")
        masks.extend([0] * (36 - len(masks)))
        lines.extend((f"case {name}", "d3d 7", "d3ddev hal 32 40 36", "d3dclear 0",
                      f"d3dline 0xffffffff {x0} {y0} {x1} {y1}", "d3ddump", "end"))
        expected.extend((f"case {name}", "d3d ok", "d3ddev ok", "dd rt 40 36 32"))
        for mask in masks:
            expected.append("".join("ffffff00" if mask & (1 << x) else "00000000"
                                    for x in range(40)))
    expected.append("done")
    with TemporaryDirectory() as directory:
        tape = Path(directory) / "lines.txt"
        tape.write_text("\n".join(lines) + "\n", encoding="ascii")
        command = [executors / "kikizake_d3d7wide-32.exe", tape]
        for run in range(1, 31):
            actual = subprocess.check_output(command, encoding="ascii", timeout=45)
            for number, (want, got) in enumerate(zip(expected, actual.splitlines(), strict=True), 1):
                if want != got:
                    raise ValueError(f"run {run} line {number}: expected {want}, got {got}")
    print("Verified all seven x86 HAL line masks in 30 runs.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
