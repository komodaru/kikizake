"""Strict reader for the independent hosted factory/display-mode receipt."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import unittest


def match(pattern, line):
    m = re.fullmatch(pattern, line)
    if not m:
        raise ValueError("unexpected probe line: " + line)
    return m.groups()


def parse(raw, bits):
    lines = raw.decode("ascii").splitlines()
    if bits not in ("32", "64") or len(lines) < 3 or lines[0] != f"d3d9ex-observation-v1 {bits}" or lines[-1] != "done":
        raise ValueError("invalid header, architecture or completion")
    results = {}
    rows = lines[1:-1]
    if len(rows) == 1 and " missing " in rows[0]:
        layer, error = match(r"(module|factory) missing ([1-9][0-9]{0,9})", rows[0])
        return {"state": f"{layer}_missing", "win32_error": int(error), "results": results}
    status, obj = match(r"factory ([0-9a-f]{8}) object ([01])", rows.pop(0))
    results["Direct3DCreate9Ex"] = {"hresult": status, "object": obj == "1"}
    if int(status, 16) >= 0x80000000 and obj == "0" and not rows:
        return {"state": "factory_returned_error", "results": results}
    if int(status, 16) >= 0x80000000 or obj != "1" or not rows:
        raise ValueError("inconsistent factory result")
    count, = match(r"adapters ([0-9]{1,10})", rows.pop(0))
    results["IDirect3D9.GetAdapterCount"] = int(count)
    if int(count) == 0 and not rows:
        return {"state": "no_adapter", "results": results}
    if int(count) == 0 or len(rows) != 1:
        raise ValueError("unexpected display-mode evidence")
    status, values = match(r"mode ([0-9a-f]{8})((?: [0-9]{1,10}){6})?", rows[0])
    failed = int(status, 16) >= 0x80000000
    if failed == bool(values):
        raise ValueError("inconsistent mode result")
    result = {"adapter": 0, "hresult": status}
    if values:
        keys = ("width", "height", "refresh_hz", "format", "scan_line_ordering", "rotation")
        result.update(zip(keys, map(int, values.split())))
    results["IDirect3D9Ex.GetAdapterDisplayModeEx"] = result
    return {"state": "mode_returned_error" if failed else "mode_observed", "results": results}


class ReceiptTest(unittest.TestCase):
    def test_positive_and_explicit_absence(self):
        def run(data):
            return parse(("d3d9ex-observation-v1 32\n" + data + "\ndone\n").encode(), "32")
        self.assertEqual(run("module missing 126")["results"], {})
        self.assertEqual(run("factory missing 127")["results"], {})
        self.assertEqual(run("factory 8876086c object 0")["state"], "factory_returned_error")
        self.assertEqual(run("factory 00000000 object 1\nadapters 0")["state"], "no_adapter")
        got = run("factory 00000000 object 1\nadapters 1\nmode 00000000 1920 1080 60 22 1 1")
        self.assertEqual(got["results"]["IDirect3D9Ex.GetAdapterDisplayModeEx"]["width"], 1920)
        self.assertEqual(run("factory 00000000 object 1\nadapters 1\nmode 8876086c")["state"], "mode_returned_error")

    def test_rejects_partial_or_contradictory_results(self):
        for raw in (
            b"d3d9ex-observation-v1 64\nmodule missing 126\ndone\n",
            b"d3d9ex-observation-v1 32\nmodule missing 126\n",
            b"d3d9ex-observation-v1 32\nfactory 00000000 object 0\ndone\n",
            b"d3d9ex-observation-v1 32\nfactory 00000000 object 1\nadapters 1\nmode 00000000\ndone\n",
            b"d3d9ex-observation-v1 32\nfactory 00000000 object 1\nadapters 0\nmode 8876086c\ndone\n",
        ):
            with self.assertRaises(ValueError):
                parse(raw, "32")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bits", choices=("32", "64"), required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--tested", required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("exe", type=Path)
    args = parser.parse_args()
    for sha in (args.tested, args.head):
        match(r"[0-9a-f]{40}", sha)
    if subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != args.tested:
        raise ValueError("tested revision differs from checkout")
    captured = subprocess.run([str(args.exe.resolve())], capture_output=True, timeout=25, check=True)
    if captured.stderr:
        raise ValueError("unexpected stderr")
    receipt = parse(captured.stdout, args.bits)
    receipt.update({
        "arch_bits": int(args.bits), "tested_sha": args.tested, "pr_head_sha": args.head,
        "stdout_sha256": hashlib.sha256(captured.stdout).hexdigest(),
        "probe_sha256": hashlib.sha256(Path("tests/d3d9ex_observe.cpp").read_bytes()).hexdigest(),
        "validator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    })
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "stdout.txt").write_bytes(captured.stdout)
    (args.out / "receipt.json").write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="ascii")


if __name__ == "__main__":
    main()
