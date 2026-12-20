"""Measure a single named blend fixture without replacing prior recordings."""
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
CASE = b"""# One in-bounds 24-bit to 32-bit PlgBlt.\ncase plgblt-cross-bpp24
dib 0 8 8 32 td
dib 1 2 2 24 td
poke 1 0 0 0000ff
poke 1 1 0 00ff00
poke 1 0 1 ff0000
poke 1 1 1 204060
plgblt 0 2 2 5 2 1 5 1 0 0 2 2
dump 0
end
"""


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in {"32", "64"}:
        raise SystemExit("usage: capture_plgblt_blend.py <32|64> <mingw-header-path>")
    bits, headers = sys.argv[1:]
    case = ROOT / "cases" / "plgformat.txt"
    with case.open("xb") as target:
        target.write(CASE)
    try:
        subprocess.run(
            [sys.executable, "runner/msvc/build.py", "--mingw-headers", headers,
             "--out", "out", "plgformat"],
            cwd=ROOT, check=True,
        )
        exe = ROOT / "out" / f"msvc_plgformat-{bits}.exe"
        run = subprocess.run([str(exe)], cwd=ROOT, capture_output=True, check=False)
        observed = run.stdout.replace(b"\r\n", b"\n")
        if run.returncode != 0 or not observed.endswith(b"\ndone\n"):
            raise SystemExit("isolated PlgBlt recording failed")
        if b"\ncase plgblt-cross-bpp24\nret 1\npx 0 8 8 32\n" not in observed:
            raise SystemExit("the isolated runner did not capture the required case")
        print("PLGFORMAT_EXIT 0", flush=True)
        print(observed.decode("ascii"), end="", flush=True)
        subprocess.run([sys.executable, "runner/golden.py", "src", f"plgformat-{bits}"],
                       cwd=ROOT, check=True)
    finally:
        case.unlink()


if __name__ == "__main__":
    main()
