"""Reviewed standalone DirectWrite archive observations (not coverage)."""

import argparse
import csv
import hashlib
from pathlib import Path
import runpy
import sys

PROBE = "dwritelayout"
SOURCE = "52f286a1e07806362c57bd7bf475d3b822b8a5d376e52227468f589b0bca69f0"
STDOUT = "9846b2ffb4cc99c6078bee04bf6cbaa99ca2f53084c0b3cc1942570e7f31d61d"
# A representative result for each reviewed call site in this exact archive.
# These are SDK identities, not a join to the current WinMD coverage denominator.
BINDINGS = (
    ("DWriteCreateFactory", 87, 1, "success"),
    ("IDWriteFactory.CreateTextFormat", 90, 2, "success"),
    ("IDWriteTextLayout.GetLineMetrics", 69, 3, "insufficient_buffer"),
    ("IDWriteTextLayout.GetClusterMetrics", 75, 5, "insufficient_buffer"),
    ("IDWriteTextLayout.Draw", 81, 12, "success"),
    ("IDWriteTextLayout1.SetCharacterSpacing", 107, 64, "success"),
    ("IDWriteFont.CreateFontFace", 127, 66, "success"),
    ("IDWriteFontFace.GetGlyphIndices", 131, 67, "success"),
    ("IDWriteFactory2.TranslateColorGlyphRun", 136, 68, "no_color"),
    ("IDWriteFontFace.GetGlyphRunOutline", 148, 72, "success"),
)


def reviewed_lines(computed_source, recorded_source, exit_status, stdout):
    # The binding line numbers are meaningful only at these reviewed exact bytes.
    # Changed, partial and skipped captures become unknown, not nominal coverage.
    if (
        computed_source != SOURCE
        or recorded_source.strip() != SOURCE
        or exit_status.strip() != "0"
        or hashlib.sha256(stdout).hexdigest() != STDOUT
    ):
        return ()
    return stdout.decode("utf-8").splitlines()


def collect(root):
    source_hash = runpy.run_path(str(root / "probes/golden.py"))["src_hash"]
    rows = []
    for arch in ("32", "64"):
        sample = f"{PROBE}-{arch}"
        rel = f"golden/probes/{sample}"
        archive = root / rel
        try:
            lines = reviewed_lines(
                source_hash(sample),
                (archive / "src").read_text(encoding="ascii"),
                (archive / "exit").read_text(encoding="ascii"),
                (archive / "stdout.txt").read_bytes(),
            )
        except FileNotFoundError:
            continue
        for symbol, source_line, result_line, outcome in BINDINGS if lines else ():
            rows.append((
                symbol, arch, outcome, f"probes/src/{PROBE}.c#L{source_line}",
                f"{rel}/stdout.txt#L{result_line}", lines[result_line - 1],
            ))
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args()
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(("sdk_identity", "arch_bits", "outcome", "source", "archive", "result"))
    writer.writerows(collect(args.root))


if __name__ == "__main__":
    main()
