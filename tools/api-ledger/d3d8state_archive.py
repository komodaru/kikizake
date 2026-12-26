"""Export reviewed x86 Direct3D 8 replies separately from all coverage totals."""

from hashlib import sha256
from pathlib import Path
import re
import tempfile

import windows
from build import csv_file
from supplement import ROOT, snapshot_files


PROBE = "d3d8state"
ARCHIVE = "golden/probes/d3d8state-32"
SOURCE = "42d7b2b1dc244a95795d16d583117986afe87d59abd67d7d339811f8f63dfe8e"
STDOUT = "71a7b86918a5babc7ef69c8eb9b595aba1f3d357ec7331157fa150e07f05c96e"
_DWORD = r"(?:0|0x[1-9a-f][0-9a-f]{0,7})"
_D8_ONLY = (10, 30, 40, 47, 153, 164)


def snapshot(root):
    paths = ["probes/src/d3d8state*", ARCHIVE]
    paths.extend(f"probes/{name}" for name in windows.PROBE_COMMON)
    return snapshot_files(root, paths)


def collect(root):
    # probe_output checks the recorded source stamp and the process exit.
    output = windows.probe_output(root, PROBE, "32")
    if windows.probe_src_hash(root, PROBE) != SOURCE:
        raise ValueError("unreviewed d3d8state source")
    if sha256((root / ARCHIVE / "stdout.txt").read_bytes()).hexdigest() != STDOUT:
        raise ValueError("unreviewed d3d8state transcript")
    calls = windows.probe_calls(root, PROBE)
    rows = []
    replies = iter(output)

    def reply(pattern, *sites, failure=None):
        ln, text = next(replies)
        if text == failure:
            return
        if not re.fullmatch(pattern, text):
            raise ValueError(f"unexpected d3d8state reply at {ln}")
        for site in sites:
            names = [s for s, lines in calls.items() if s.startswith("IDirect3D") and site in lines]
            if len(names) != 1:
                raise ValueError(f"ambiguous d3d8state call at {site}")
            rows.append((names[0], "32", f"probes/src/{PROBE}.c#L{site}",
                         f"{ARCHIVE}/stdout.txt#L{ln}", text))

    for device in (0, 1):
        reply(f"device {device}: CreateDevice 0", 26)
        # '=' is printed only for D3D_OK. 0xbaadcafe differs from the
        # caller's 0xdeadbeef initializer and does not imply a defined state.
        for state in range(256):
            label = f"{device} rs {state}"
            reply(f"{label} = {_DWORD}", 31, failure=f"{label}: Get 0x8876086c")
        for stage in (0, 7):
            for state in range(30):
                reply(f"{device} tss {stage} {state}: 0 = {_DWORD}", 39)
        # Both HRESULTs and the readback value belong to this one line.
        for state in _D8_ONLY:
            reply(f"{device} set rs {state} to 1: 0, reads 0 0x1", 45, 46)
        # The device release returns a count. IDirect3D8_Release is silent.
        reply(f"{device} Release 0", 49)
    return rows


def generate(root, sha, out):
    rows = collect(root)
    out.mkdir(parents=True, exist_ok=True)
    csv_file(out, "d3d8-windows-evidence", "symbol arch_bits source archive result", rows)
    (out / "commit.txt").write_text(sha + "\n", encoding="ascii")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        generate(root, snapshot(root), ROOT / "target/d3d8state-x86")
