"""Disposable artifact-only capture of the ordinary blend runner."""
import hashlib
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
CASE = b"""case plgblt-cross-bpp24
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
    cases = ROOT / "cases" / "blend.txt"
    base = cases.read_bytes()
    if not base.endswith(b"\n") or CASE.split(b"\n", 1)[0] in base:
        raise SystemExit("unexpected baseline case file")

    target = ROOT / "plgblt-capture"
    target.mkdir(exist_ok=True)
    expanded = base + CASE
    try:
        cases.write_bytes(expanded)
        subprocess.run(
            [sys.executable, "runner/msvc/build.py", "--mingw-headers", headers,
             "--out", str(target), "blend"],
            cwd=ROOT, check=True,
        )
        exe = target / f"msvc_blend-{bits}.exe"
        measured = subprocess.run([str(exe)], cwd=ROOT, capture_output=True, check=False)
        raw = measured.stdout.replace(b"\r\n", b"\n")
        (target / "stdout.txt").write_bytes(raw)
        (target / "exit").write_text(f"{measured.returncode}\n", encoding="ascii")
        (target / "cases.sha256").write_text(hashlib.sha256(expanded).hexdigest()+"\n", encoding="ascii")
        src = subprocess.run([sys.executable, "runner/golden.py", "src", f"blend-{bits}"],
                             cwd=ROOT, capture_output=True, check=True)
        (target / "src").write_bytes(src.stdout.replace(b"\r\n", b"\n"))
        if measured.stderr:
            (target / "stderr.txt").write_bytes(measured.stderr)
    finally:
        cases.write_bytes(base)
    if measured.returncode != 0 or not raw.endswith(b"\ndone\n"):
        raise SystemExit("blend measurement did not complete")
    case_line = CASE.split(b"\n", 1)[0] + b"\n"
    preceding, present, observation = raw.partition(case_line)
    if not present or observation.count(b"\ncase ") or not observation.startswith(b"ret 1\n"):
        raise SystemExit("missing or unsuccessful appended PlgBlt case")
    golden = (ROOT / "golden" / f"blend-{bits}" / "stdout.txt").read_bytes().replace(b"\r\n", b"\n")
    if preceding + b"done\n" != golden:
        raise SystemExit("the MSVC blend baseline differs from the existing recording; do not import")
    print(f"BLEND_CAPTURE bits={bits} matching_baseline_bytes={len(preceding)}")
    print(observation.decode("ascii"), end="")


if __name__ == "__main__":
    main()
