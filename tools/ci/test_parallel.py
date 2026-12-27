#!/usr/bin/env python3
"""`cargo test`, its test binaries side by side.

cargo runs one test binary after another, so a binary with one long test leaves the other cores
idle. This builds them as cargo does, runs one per core at once, and prints each one's output
whole when it ends, so no two interleave. It exits 1 if any binary or the doc tests fail, and
2 if nothing was built to run.

On a pull request (GITHUB_EVENT_NAME) the tests of HEAVY are left to main, which runs every test
on each push and every morning, so that a pull request answers within five minutes. A test file
the pull request changes runs whole.
"""

import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed

CARGO = ["cargo", "test", "--locked", "--release"]

# What a pull request leaves to main: a whole binary (None), or only the tests named. A name no
# build has fails the run, so that a renamed test does not quietly change what is left out.
HEAVY = {
    "compile_fail": None,
    "laws_conv": None,
    "laws_d3d12_args": None,
    "laws_d3dres": None,
    "laws_d3dx9_convert": None,
    "laws_d3dx9_dxt": None,
    "laws_d3dx9_f16": None,
    "laws_dd": None,
    "laws_dwrite_face": None,
    "laws_dwrite_gdi_edge": None,
    "laws_dwrite_layout": None,
    "laws_dwrite_raster": None,
    "laws_dwrite_run": None,
    "laws_dxtenc": None,
    "laws_gdistretch": None,
    "laws_opengl": None,
    "spec": ("clauses_have_their_evidence", "every_clause_is_reached_and_known"),
    "verification": ("sampled_mirrors_reach_their_whole_ranges",),
    "windows": ("models_match_windows", "no_generated_line_is_bad"),
}

# Started first, so that none of them starts last (seconds on the CI runner; a name missing here
# only starts later, every binary still runs).
SLOW = ["verification", "laws_conv", "windows", "spec", "laws_dwrite_raster",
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


def missing(binaries, heavy, listing):
    """the entries of heavy that name no built binary or test; listing(path) is its --list"""
    paths = dict(binaries)
    gone = []
    for name, tests in heavy.items():
        if name not in paths:
            gone.append(name)
        elif tests is not None:
            have = {line.rsplit(": ", 1)[0] for line in listing(paths[name]).splitlines()}
            gone.extend(f"{name}::{test}" for test in tests if test not in have)
    return gone


def without_heavy(binaries, heavy, changed):
    """(binaries to run, arguments by name): heavy left out but for the changed test files"""
    left = {name: tests for name, tests in heavy.items() if f"tests/{name}.rs" not in changed}
    kept = [b for b in binaries if b[0] not in left or left[b[0]] is not None]
    skips = {name: ["--exact"] + [word for test in tests for word in ("--skip", test)]
             for name, tests in left.items() if tests is not None}
    return kept, skips


def run(binaries, root, workers, out, arguments={}):
    """runs every binary from the package root, as cargo does; the names of those that failed"""
    environment = dict(os.environ, CARGO_MANIFEST_DIR=root)
    failed = []

    def one(binary):
        return subprocess.run([binary[1], "--nocapture"] + arguments.get(binary[0], []), cwd=root, env=environment,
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


def cargo(event):
    """cargo test for the workflow run of `event`: a pull request builds this crate at the first
    optimization level (a fifth less time to build, and the tests it runs are the light ones),
    the dependencies as main does, so that its cache of them still serves"""
    return CARGO + (["--config", "profile.release.package.kikizake.opt-level=1"] if event == "pull_request" else [])


def main():
    root = os.getcwd()
    test = cargo(os.environ.get("GITHUB_EVENT_NAME"))
    build = subprocess.run(test + ["--no-run", "--message-format=json-render-diagnostics"],
                           stdout=subprocess.PIPE, text=True)
    if build.returncode != 0:
        return build.returncode
    binaries = executables(build.stdout)
    if not binaries:
        print("error: cargo built no test binary", file=sys.stderr)
        return 2
    gone = missing(binaries, HEAVY, lambda path: subprocess.run(
        [path, "--list"], stdout=subprocess.PIPE, text=True, check=True).stdout if path else "")
    if gone:
        print(f"error: HEAVY names what no build has: {' '.join(gone)}", file=sys.stderr)
        return 2
    arguments = {}
    if os.environ.get("GITHUB_EVENT_NAME") == "pull_request":
        changed = subprocess.run(["git", "diff", "--name-only", "HEAD^1", "HEAD"],
                                 stdout=subprocess.PIPE, text=True, check=True).stdout.split()
        binaries, arguments = without_heavy(binaries, HEAVY, changed)
    failed = run(binaries, root, os.cpu_count() or 1, sys.stdout.buffer, arguments)
    docs = subprocess.run(test + ["--doc"]).returncode
    print(f"{len(binaries)} test binaries, {len(failed)} failed{': ' if failed else ''}{' '.join(failed)}")
    return 1 if failed or docs != 0 else 0


if __name__ == "__main__":
    sys.exit(main())
