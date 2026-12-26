"""Replay clipped Gouraud controls on the Windows Server 2025 x86 HAL runner."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]


def controls(path):
    lines = []
    for block in (ROOT / path).read_text(encoding="ascii").split("case ")[1:]:
        if block.startswith("clip-order-"):
            lines.append("case " + block.removesuffix("done\n"))
    if len(lines) != 23:
        raise ValueError(f"{path}: expected 18 winding controls and 5 multi-plane draws")
    return "".join(lines)


def verify(executors):
    expected = ("kikizake d3d7shade\n" + controls("golden/d3d7shade-32/stdout.txt") + "done\n").splitlines()
    with TemporaryDirectory() as directory:
        tape = Path(directory) / "clip-order.txt"
        tape.write_text(controls("cases/d3d7shade.txt"), encoding="ascii")
        command = [executors / "kikizake_d3d7shade-32.exe", tape]
        for run in range(1, 31):
            output = subprocess.check_output(command, encoding="ascii", timeout=45)
            for number, (want, got) in enumerate(zip(expected, output.splitlines(), strict=True), 1):
                if want != got:
                    raise ValueError(f"run {run} line {number}: expected {want}, got {got}")
    print("Verified coverage and colors of 23 clipped Gouraud draws in 30 runs.")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
