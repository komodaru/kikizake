"""Audit x86 archives and explicit case declarations separately from WinMD totals."""

import argparse
import io
import subprocess
import tarfile
import tempfile
from pathlib import Path

import catalog
import directwrite_archive
import dx_windows_archive
import legacy
import presence
import windows
from build import api_id, csv_file

ROOT = Path(__file__).resolve().parents[2]


def snapshot(root):
    suites = set(legacy.MAPPINGS) | set(dx_windows_archive.PINS)
    paths = ["runner", "cases", "spec/calls-suites.txt", "spec/calls.txt",
             "probes/src/dwritelayout.c", "golden/probes/dwritelayout-32"]
    paths.extend(f"probes/{name}" for name in windows.PROBE_COMMON)
    paths.extend(f"golden/{suite}-32" for suite in sorted(suites))
    return snapshot_files(root, paths)


def snapshot_files(root, paths):
    git = ["git", "-C", str(ROOT), "-c", "core.autocrlf=false"]
    sha = subprocess.check_output([*git, "rev-parse", "HEAD"], text=True).strip()
    data = subprocess.check_output([*git, "archive", sha, *paths])
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        archive.extractall(root, filter="data")
    return sha


def generate(root, sha, pins, metadata, out):
    sources = {f"runner/{p.name}": p.read_bytes() for p in (root / "runner").iterdir()
               if p.suffix in (".c", ".h") or p.name == "build.sh"}
    legacy.generate(pins, lambda path: (root / path).read_bytes(), out, sha, sources)
    csv_file(out, "directwrite-windows-evidence", "sdk_identity arch_bits outcome source archive result",
             directwrite_archive.collect(root))
    csv_file(out, "dx-windows-evidence", "scope arch_bits sdk_identity case fixture source archive result",
             dx_windows_archive.collect(root))
    with metadata.open(encoding="utf8") as stream:
        cat = catalog.Catalog(stream)
    present, unknown = presence.collect(root, cat, windows.RULES)
    csv_file(out, "explicit-cases", "id case source",
             [(api_id(key), *row) for key, row in sorted(present.items())])
    csv_file(out, "unresolved-cases", "symbol reason case source",
             [(key, *row) for key, row in sorted(unknown.items())])
    (out / "commit.txt").write_text(sha + "\n", encoding="ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-dir", type=Path, help="read all four pinned declarations offline")
    args = parser.parse_args()
    pins = {name: legacy.read_pin(name, args.source_dir) for name in legacy.PINS}
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        generate(root, snapshot(root), pins, ROOT / "target/win32.tsv", ROOT / "target/supplement-x86")
