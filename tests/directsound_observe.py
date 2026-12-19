"""Validate and seal DirectSound observations; no device names are recorded."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

LIMIT = 64


def require(pattern, line):
    match = re.fullmatch(pattern, line)
    if not match:
        raise ValueError("unexpected probe line")
    return match.groups()


def parse(raw, bits):
    lines = raw.decode("ascii").splitlines()
    if (bits not in ("32", "64") or len(lines) not in (3, 4)
            or lines[0] != f"directsound-observation-v1 {bits}" or lines[-1] != "done"):
        raise ValueError("invalid architecture, framing or completion")
    if len(lines) == 3:
        error, = require(r"module missing ([1-9][0-9]{0,9})", lines[1])
        return {"module": "missing", "win32_error": int(error)}
    results = {"module": "loaded"}
    if lines[1] == "enumerate missing":
        results["enumeration"] = {"state": "export_missing"}
    else:
        hr, count, aliases, capped = require(
            r"enumerate ([0-9a-f]{8}) callbacks ([0-9]{1,2}) default_aliases ([0-9]{1,2}) limit_reached ([01])", lines[1])
        count, aliases, capped = int(count), int(aliases), capped == "1"
        if not 0 <= aliases <= count <= LIMIT or capped != (count == LIMIT):
            raise ValueError("inconsistent enumeration counts")
        results["enumeration"] = {"state": "returned", "hresult": hr, "callbacks": count,
                                  "default_aliases": aliases, "limit_reached": capped}
    if lines[2] == "factory missing":
        results["factory"] = {"state": "export_missing"}
    else:
        hr, obj = require(r"factory ([0-9a-f]{8}) object ([01])", lines[2])
        present = obj == "1"
        if present != (int(hr, 16) < 0x80000000):
            raise ValueError("inconsistent factory result")
        results["factory"] = {"state": "returned", "hresult": hr, "object": present}
    return results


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
    def test_realistic_results_are_distinguished(self):
        header = b"directsound-observation-v1 32\n"
        def run(data):
            return parse(header + data + b"\ndone\n", "32")
        self.assertEqual(run(b"module missing 126")["module"], "missing")
        r = run(b"enumerate missing\nfactory 88780078 object 0")
        self.assertEqual(r["enumeration"]["state"], "export_missing")
        self.assertEqual(r["factory"]["hresult"], "88780078")
        r = run(b"enumerate 00000000 callbacks 0 default_aliases 0 limit_reached 0\nfactory missing")
        self.assertEqual(r["enumeration"]["callbacks"], 0)
        r = run(b"enumerate 00000000 callbacks 64 default_aliases 1 limit_reached 1\nfactory 00000000 object 1")
        self.assertTrue(r["factory"]["object"])
        self.assertTrue(r["enumeration"]["limit_reached"])

    def test_negative_inputs_publish_no_receipt(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            for raw in (
                b"directsound-observation-v1 64\nmodule missing 126\ndone\n",
                b"directsound-observation-v1 32\nmodule missing 126\n",
                b"directsound-observation-v1 32\nenumerate 00000000 callbacks 1 default_aliases 2 limit_reached 0\nfactory missing\ndone\n",
                b"directsound-observation-v1 32\nenumerate 00000000 callbacks 64 default_aliases 0 limit_reached 0\nfactory missing\ndone\n",
                b"directsound-observation-v1 32\nenumerate missing\nfactory 00000000 object 0\ndone\n",
                b"directsound-observation-v1 32\nenumerate missing\nfactory 88780078 object 1\ndone\n",
            ):
                with self.assertRaises(ValueError):
                    seal(raw, "32", out, {})
                self.assertFalse(out.exists())

    def test_valid_receipt_leaves_existing_receipt_unchanged(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            raw = b"directsound-observation-v1 32\nmodule missing 126\ndone\n"
            seal(raw, "32", out, {})
            self.assertEqual((out / "stdout.txt").read_bytes(), raw)
            with self.assertRaises(FileExistsError):
                seal(raw.replace(b"126", b"127"), "32", out, {})
            self.assertEqual((out / "stdout.txt").read_bytes(), raw)

    def test_failed_write_never_publishes_receipt(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            raw = b"directsound-observation-v1 32\nmodule missing 126\ndone\n"
            with patch.object(Path, "write_text", side_effect=OSError("simulated disk failure")):
                with self.assertRaises(OSError):
                    seal(raw, "32", out, {})
            self.assertFalse(out.exists())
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
        require(r"[0-9a-f]{40}", revision)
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
        "probe_sha256": hashlib.sha256(Path("tests/directsound_observe.cpp").read_bytes()).hexdigest(),
        "validator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    })


if __name__ == "__main__":
    main()
