#!/usr/bin/env python3
"""`cargo test`, its test binaries side by side.

cargo runs one test binary after another, so a binary with one long test leaves the other cores
idle. This builds them as cargo does, runs one per core at once, and prints each one's output
whole when it ends, so no two interleave. It exits 1 if any binary or the doc tests fail, and
2 if nothing was built to run.
"""

import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed

CARGO = ["cargo", "test", "--locked", "--release"]

# Started first, so that none of them starts last (seconds on the CI runner; a name missing here
# only starts later, every binary still runs).
SLOW = ["laws_d3d12_f32", "verification", "laws_conv", "windows", "spec", "laws_dwrite_raster",
        "laws_d3dx9_convert", "laws_d3dx9_dxt", "laws_d3dx9_f16", "laws_dxtenc", "laws_d3dres",
        "compile_fail", "laws_opengl"]


def executables(messages):
    """(name, path) of every test binary in cargo's JSON messages, the slow ones first"""
    found = []
    for line in messages.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable") and message["profile"]["test"]:
            found.append((message["target"]["name"], message["executable"]))
    return sorted(found, key=lambda b: (SLOW.index(b[0]) if b[0] in SLOW else len(SLOW), b[0], b[1]))


def run(binaries, root, workers, out):
    """runs every binary from the package root, as cargo does; the names of those that failed"""
    environment = dict(os.environ, CARGO_MANIFEST_DIR=root)
    failed = []

    def one(binary):
        return subprocess.run([binary[1], "--nocapture"], cwd=root, env=environment,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

    with ThreadPoolExecutor(max_workers=workers) as pool:
        running = {pool.submit(one, b): b for b in binaries}
        for done in as_completed(running):
            name, path = running[done]
            result = done.result()
            out.write(f"     Running {name} ({path})\n".encode())
            out.write(result.stdout)
            if not result.stdout.endswith(b"\n"):
                out.write(b"\n")
            if result.returncode != 0:
                out.write(f"error: test binary {name} failed: {result.returncode}\n".encode())
                failed.append(name)
            out.flush()
    return sorted(failed)


def main():
    root = os.getcwd()
    build = subprocess.run(CARGO + ["--no-run", "--message-format=json-render-diagnostics"],
                           stdout=subprocess.PIPE, text=True)
    if build.returncode != 0:
        return build.returncode
    binaries = executables(build.stdout)
    if not binaries:
        print("error: cargo built no test binary", file=sys.stderr)
        return 2
    failed = run(binaries, root, os.cpu_count() or 1, sys.stdout.buffer)
    docs = subprocess.run(CARGO + ["--doc"]).returncode
    print(f"{len(binaries)} test binaries, {len(failed)} failed{': ' if failed else ''}{' '.join(failed)}")
    return 1 if failed or docs != 0 else 0


if __name__ == "__main__":
    sys.exit(main())
