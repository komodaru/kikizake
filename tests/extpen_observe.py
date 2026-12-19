"""Validate and seal the bounded Windows geometric pen draw receipt."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

def read_stroke(line, label):
    match = re.fullmatch(label + r" ([01]{5}) (-|[01]{64})", line)
    if match is None:
        raise ValueError("invalid stroke result")
    flags, pixels = match.groups()
    if "01" in flags or ((pixels != "-") != (flags == "11111")):
        raise ValueError("inconsistent GDI call results")
    names = ("pen", "select", "move", "line", "flush")
    return {**dict(zip(names, (f == "1" for f in flags))),
            "center_row": None if pixels == "-" else pixels}


def parse(raw, bits):
    if not raw.endswith(b"\n") or len(raw) > 512:
        raise ValueError("unexpected receipt length or termination")
    lines = raw.decode("ascii").replace("\r\n", "\n").split("\n")[:-1]
    if (bits not in ("32", "64") or len(lines) != 4
            or lines[0] != f"extpen-observation-v1 {bits}" or lines[-1] != "done"):
        raise ValueError("invalid architecture, framing or completion")
    solid = read_stroke(lines[1], "solid")
    dashed = read_stroke(lines[2], "dash")
    a, b = solid["center_row"], dashed["center_row"]
    gaps = None
    if a is not None and b is not None:
        bounds = a.find("1"), a.rfind("1")
        continuous = bounds[0] > 0 and bounds[1] < 63 and all(c == "1" for c in a[bounds[0]:bounds[1] + 1])
        painted = b[bounds[0]:bounds[1] + 1].strip("0") if continuous else ""
        gaps = continuous and bool(painted) and "0" in painted and a != b
    return {"solid": solid, "dash": dashed, "solid_vs_dash_center_gap": gaps}


def seal(raw, bits, out, provenance):
    receipt = parse(raw, bits)
    receipt.update(provenance)
    receipt.update({"arch_bits": int(bits), "stdout_sha256": hashlib.sha256(raw).hexdigest()})
    if out.exists():
        raise FileExistsError(out)
    # Publish the receipt directory only when both validated files are complete.
    with TemporaryDirectory(dir=out.parent) as tmp:
        staged = Path(tmp) / "receipt"
        staged.mkdir()
        (staged / "stdout.txt").write_bytes(raw)
        (staged / "receipt.json").write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="ascii")
        staged.rename(out)


class ReceiptTest(unittest.TestCase):
    header = b"extpen-observation-v1 64\n"
    solid = b"solid 11111 " + b"0" * 4 + b"1" * 56 + b"0" * 4
    dash = b"dash 11111 " + b"0000" + b"11110000" * 7 + b"0000"

    def frame(self, solid, dash):
        return self.header + solid + b"\n" + dash + b"\ndone\n"

    def test_observed_distinction_and_alternates(self):
        raw = self.frame(self.solid, self.dash)
        self.assertTrue(parse(raw.replace(b"\n", b"\r\n"), "64")["solid_vs_dash_center_gap"])
        same = self.frame(self.solid, self.solid.replace(b"solid", b"dash"))
        self.assertFalse(parse(same, "64")["solid_vs_dash_center_gap"])
        none = parse(self.frame(self.solid, b"dash 00000 -"), "64")
        self.assertFalse(none["dash"]["pen"])
        self.assertIsNone(none["solid_vs_dash_center_gap"])

    def test_rejects_wrong_arch_or_inconsistent_calls(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "receipt"
            for raw in (
                self.frame(self.solid, self.dash).replace(b"v1 64", b"v1 32"),
                self.frame(self.solid, self.dash)[:-1],
                self.frame(self.solid, b"dash 11110 " + b"0" * 64),
                self.frame(self.solid, b"dash 01000 -"),
                self.frame(self.solid, b"dash 11111 -"),
                self.frame(self.solid, self.dash[:-1]),
                self.frame(self.solid, self.dash) + b"extra\n",
            ):
                with self.assertRaises(ValueError):
                    seal(raw, "64", out, {})
                self.assertFalse(out.exists())

    def test_atomic_seal_and_no_overwrite(self):
        raw = self.frame(self.solid, self.dash)
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "receipt"
            with patch.object(Path, "write_text", side_effect=OSError("simulated write failure")):
                with self.assertRaises(OSError):
                    seal(raw, "64", out, {})
            self.assertEqual(list(out.parent.iterdir()), [])
            seal(raw, "64", out, {})
            self.assertEqual(raw, (out / "stdout.txt").read_bytes())
            with self.assertRaises(FileExistsError):
                seal(raw, "64", out, {})


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--bits", choices=("32", "64"), required=True)
    cli.add_argument("--out", type=Path, required=True)
    cli.add_argument("--tested", required=True)
    cli.add_argument("--head", required=True)
    cli.add_argument("exe", type=Path)
    args = cli.parse_args()
    for revision in (args.tested, args.head):
        if re.fullmatch(r"[0-9a-f]{40}", revision) is None:
            raise ValueError("invalid revision")
    if subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != args.tested:
        raise ValueError("tested revision differs from checkout")
    parents = subprocess.check_output(["git", "cat-file", "-p", "HEAD"], text=True).split("\n\n", 1)[0].splitlines()
    parents = [line.removeprefix("parent ") for line in parents if line.startswith("parent ")]
    if args.tested != args.head and (len(parents) != 2 or parents[1] != args.head):
        raise ValueError("checked-out merge does not contain the exact PR head")
    output = subprocess.run([str(args.exe.resolve())], capture_output=True, timeout=25, check=True)
    if output.stderr:
        raise ValueError("unexpected stderr")
    seal(output.stdout, args.bits, args.out, {
        "tested_sha": args.tested, "pr_head_sha": args.head,
        "windows_build": sys.getwindowsversion().build,
        "exit_code": output.returncode,
        "stderr_bytes": len(output.stderr),
        "probe_sha256": hashlib.sha256(Path("tests/extpen_observe.cpp").read_bytes()).hexdigest(),
        "validator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    })


if __name__ == "__main__":
    main()
