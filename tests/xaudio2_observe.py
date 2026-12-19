"""Validate and seal the bounded Windows XAudio2 factory call receipt."""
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

def parse(raw, bits):
    if not raw.endswith(b"\n") or len(raw) > 512:
        raise ValueError("unexpected receipt length or termination")
    lines = raw.decode("ascii").replace("\r\n", "\n").split("\n")[:-1]
    if (bits not in ("32", "64") or len(lines) not in (3, 4)
            or lines[0] != f"xaudio2-observation-v1 {bits}" or lines[-1] != "done"):
        raise ValueError("invalid architecture, framing or completion")
    if len(lines) == 3:
        missing = re.fullmatch(r"module missing ([1-9][0-9]{0,9})", lines[1])
        if missing is None or int(missing[1]) > 0xffffffff:
            raise ValueError("invalid module-missing result")
        return {"module": "missing", "win32_error": int(missing[1])}

    version = re.fullmatch(r"runtime xaudio2_9\.dll ([0-9]{1,5}(?:\.[0-9]{1,5}){3})", lines[1])
    if version is None or any(int(part) > 0xffff for part in version[1].split(".")):
        raise ValueError("invalid runtime version")
    receipt = {"module": "loaded", "runtime_file": "xaudio2_9.dll", "runtime_version": version[1]}
    factory = {"api": "XAudio2Create"}
    receipt["factory"] = factory
    if lines[2] == "factory missing":
        factory["state"] = "export_missing"
        return receipt
    match = re.fullmatch(r"factory ([0-9a-f]{8}) object ([01])", lines[2])
    if match is None:
        raise ValueError("invalid factory result")
    hr, flag = match.groups()
    present = flag == "1"
    if present != (int(hr, 16) < 0x80000000):
        raise ValueError("inconsistent factory result")
    factory.update({"state": "returned", "hresult": hr, "object": present})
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
    header = b"xaudio2-observation-v1 64\n"

    def run_result(self, body):
        return parse(self.header + body + b"\ndone\n", "64")

    runtime = b"runtime xaudio2_9.dll 10.0.26100.1\n"

    def test_reachable_outcomes(self):
        self.assertEqual(self.run_result(b"module missing 126")["module"], "missing")
        self.assertEqual(self.run_result(self.runtime + b"factory missing")["factory"]["state"], "export_missing")
        failed = self.run_result(self.runtime + b"factory 88960001 object 0")
        self.assertEqual(failed["runtime_version"], "10.0.26100.1")
        self.assertEqual(failed["factory"], {"api": "XAudio2Create", "state": "returned",
                                            "hresult": "88960001", "object": False})
        success = self.header.replace(b"64", b"32") + self.runtime + b"factory 00000000 object 1\ndone\n"
        self.assertTrue(parse(success.replace(b"\n", b"\r\n"), "32")["factory"]["object"])

    def test_rejecting_results_never_publishes(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / "result"
            for raw in (
                self.header.replace(b"64", b"32") + self.runtime + b"factory missing\ndone\n",
                self.header + self.runtime + b"factory missing\ndone",
                self.header + self.runtime + b"factory 00000000 object 0\ndone\n",
                self.header + self.runtime + b"factory 80070057 object 1\ndone\n",
                self.header + self.runtime + b"factory 00000000 object 1\nextra\ndone\n",
                self.header + self.runtime.replace(b"xaudio2_9", b"xaudio2_8") + b"factory missing\ndone\n",
                self.header + self.runtime.replace(b"26100", b"65536") + b"factory missing\ndone\n",
                self.header + b"factory missing\ndone\n",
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
            raw = self.header + self.runtime + b"factory missing\ndone\n"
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
        "windows_build": sys.getwindowsversion().build,
        "exit_code": output.returncode,
        "stderr_bytes": len(output.stderr),
        "probe_sha256": hashlib.sha256(Path("tests/xaudio2_observe.cpp").read_bytes()).hexdigest(),
        "validator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    })


if __name__ == "__main__":
    main()
