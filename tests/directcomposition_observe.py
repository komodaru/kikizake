"""Validate and seal the bounded Windows DirectComposition call receipt."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

def result(prefix, line):
    match = re.fullmatch(prefix + r" ([0-9a-f]{8}) object ([01])", line)
    if match is None:
        raise ValueError("invalid COM result")
    hr, flag = match.groups()
    present = flag == "1"
    if present != (int(hr, 16) < 0x80000000):
        raise ValueError("inconsistent COM result")
    return {"state": "returned", "hresult": hr, "object": present}


def parse(raw, bits):
    if len(raw) > 512:
        raise ValueError("unexpected receipt length")
    lines = raw.decode("ascii").splitlines()
    if (bits not in ("32", "64") or len(lines) not in (3, 4)
            or lines[0] != f"directcomposition-observation-v1 {bits}" or lines[-1] != "done"):
        raise ValueError("invalid architecture, framing or completion")
    missing = re.fullmatch(r"module missing ([1-9][0-9]{0,9})", lines[1])
    if missing is not None and len(lines) == 3:
        return {"module": "missing", "win32_error": int(missing[1])}
    if lines[1] == "factory missing" and len(lines) == 3:
        return {"module": "loaded", "factory": {"state": "export_missing"}}
    factory = result("factory", lines[1])
    receipt = {"module": "loaded", "factory": factory}
    if factory["object"]:
        if len(lines) != 4:
            raise ValueError("missing visual result after factory success")
        receipt["visual"] = result("visual", lines[2])
    elif len(lines) != 3:
        raise ValueError("visual was called without a device")
    return receipt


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
    header = b"directcomposition-observation-v1 64\n"

    def run_result(self, body):
        return parse(self.header + body + b"\ndone\n", "64")

    def test_reachable_outcomes(self):
        self.assertEqual(self.run_result(b"module missing 126")["module"], "missing")
        self.assertEqual(self.run_result(b"factory missing")["factory"]["state"], "export_missing")
        self.assertNotIn("visual", self.run_result(b"factory 80070057 object 0"))
        self.assertFalse(self.run_result(b"factory 00000000 object 1\nvisual 8007000e object 0")["visual"]["object"])
        self.assertTrue(self.run_result(b"factory 00000000 object 1\nvisual 00000000 object 1")["visual"]["object"])

    def test_rejecting_results_never_publishes(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            for raw in (
                self.header.replace(b"64", b"32") + b"factory missing\ndone\n",
                self.header + b"factory missing\n",
                self.header + b"factory 00000000 object 0\ndone\n",
                self.header + b"factory 00000000 object 1\ndone\n",
                self.header + b"factory 80070057 object 0\nvisual 00000000 object 1\ndone\n",
                self.header + b"factory 00000000 object 1\nvisual 8007000e object 1\ndone\n",
                self.header + b"module missing 126\nvisual 8007000e object 0\ndone\n",
            ):
                with self.assertRaises(ValueError):
                    seal(raw, "64", out, {})
                self.assertFalse(out.exists())

    def test_sealed_bytes_and_overwrite_refusal(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            raw = self.header + b"module missing 126\ndone\n"
            seal(raw, "64", out, {})
            self.assertEqual((out / "stdout.txt").read_bytes(), raw)
            with self.assertRaises(FileExistsError):
                seal(raw.replace(b"126", b"127"), "64", out, {})
            self.assertEqual((out / "stdout.txt").read_bytes(), raw)

    def test_atomic_cleanup_on_json_failure(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            raw = self.header + b"factory missing\ndone\n"
            with patch.object(Path, "write_text", side_effect=OSError("simulated disk failure")):
                with self.assertRaises(OSError):
                    seal(raw, "64", out, {})
            self.assertEqual(list(out.parent.iterdir()), [])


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
        "probe_sha256": hashlib.sha256(Path("tests/directcomposition_observe.cpp").read_bytes()).hexdigest(),
        "validator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    })


if __name__ == "__main__":
    main()
