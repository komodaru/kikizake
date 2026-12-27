#!/usr/bin/env python3
"""Windows' answers in golden/<suite>-<arch>/ (stdout.txt, exit, src).

    runner/golden.py stale <exe dir>    executors whose answer is missing or older than its sources
    runner/golden.py import <run dir>   <run dir>/<name>/{stdout.txt,exit} -> golden/<name>/
    runner/golden.py verify <golden dir> [suite ...]   validate all required references
    runner/golden.py src <name>         the sha256 of an executor's sources
    runner/golden.py promote <name> <staged dir> <capture commit>
                                        promote a complete staged answer using the current checkout's policy
    runner/golden.py erases <name> <recorded> <measured>
                                        succeed if <measured> must not replace <recorded>

src covers the case file, build script and all linked runner modules and headers.
Every registered reset participates even in suites with no operations from its module.
"""
from enum import IntEnum
import hashlib
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GOLDEN = os.path.join(ROOT, "golden")


def sources(name):
    suite = re.sub(r"^kikizake_|-(32|64)$", "", name)
    r = os.path.join(ROOT, "runner")
    cases = os.path.join(ROOT, "cases", suite + ".txt")
    # build.sh links every module and main.c invokes every registered reset.
    files = sorted(f for f in os.listdir(r) if f.endswith((".c", ".h")) or f == "build.sh")
    return [cases] + [os.path.join(r, f) for f in files]


def src_hash(name):
    h = hashlib.sha256()
    for f in sources(name):
        with open(f, "rb") as source:
            h.update(os.path.basename(f).encode() + b"\0" + source.read())
    return h.hexdigest()


def read(p):
    try:
        with open(p) as f:
            return f.read().strip()
    except FileNotFoundError:
        return None


def measurement_error(directory):
    stdout = os.path.join(directory, "stdout.txt")
    size = os.stat(stdout).st_size if os.path.isfile(stdout) else 0
    if size == 0:
        return "missing or empty stdout.txt"
    status = read(os.path.join(directory, "exit"))
    if status is None or not status.isdecimal() or int(status) in (124, 125):
        return f"incomplete measurement (exit {status})"
    if int(status) == 0:
        ending = (b"\ndone\n", b"\ndone\r\n")
        with open(stdout, "rb") as output:
            header = output.readline()
            if not re.fullmatch(rb"kikizake \S+\r?\n", header):
                return "incomplete measurement (exit 0 without suite header)"
            output.seek(max(0, size - len(ending[1])))
            tail = output.read()
        if not tail.endswith(ending):
            return "incomplete measurement (exit 0 without terminal done)"
    return None


# The line each audio suite prints on a machine without an audio endpoint.
NO_ENDPOINT = {"dsound": "nodev", "xaudio2": "xamaster 80070490 0"}


def erases_audio(name, recorded, measured):
    """Whether importing `measured` would replace an answer from a machine with an audio endpoint
    by one from a machine without. Such an answer says nothing about the recorded one."""
    line = NO_ENDPOINT.get(re.sub(r"-(32|64)$", "", name))
    if line is None or not os.path.isfile(recorded):
        return False
    with open(recorded) as old, open(measured) as new:
        return line not in old.read().splitlines() and line in new.read().splitlines()


def reference_error(directory, digest):
    if read(os.path.join(directory, "src")) != digest:
        return "missing or stale source hash"
    return measurement_error(directory)


class Promotion(IntEnum):
    COPIED = 0
    AUDIO_ENDPOINT = 1
    STALE_SOURCE = 2
    CHANGED_RECORD = 3


def golden_tree(commit, name):
    """The complete committed package (including absence), not a stdout-only lease."""
    path = f"golden/{name}"
    result = subprocess.run(
        ["git", "ls-tree", commit, "--", path],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    if not result:
        return None
    match = re.fullmatch(r"040000 tree ([0-9a-f]{40})\t" + re.escape(path) + r"\n", result)
    if not match:
        raise ValueError(f"unexpected golden tree entry for {path}")
    return match[1]


def promote(name, staged, capture):
    """Install only on the *latest* detached main checkout after all checks.

    A capture is from the original run's sources, not from latest main.
    Its package may no longer be the newest even when those sources match.
    This operation is called again after each fetch/non-fast-forward retry.
    Errors are failures, not permission to replace a recorded answer.
    """
    if not re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_.-]*-(32|64)", name):
        raise ValueError("invalid executor name")
    if not re.fullmatch(r"[0-9a-f]{40}", capture):
        raise ValueError("invalid capture commit")
    # ls-tree errors (including an unavailable capture commit) propagate.
    # A changed/added/deleted package may hold newer verified evidence.
    if golden_tree(capture, name) != golden_tree("HEAD", name):
        return Promotion.CHANGED_RECORD
    # A detached worktree starts clean. Also keep any package that has
    # already changed locally (including a duplicate/staged import).
    dirty = subprocess.run(
        ["git", "status", "--porcelain=v1", "--untracked-files=all", "--", f"golden/{name}"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    if dirty:
        return Promotion.CHANGED_RECORD
    digest = src_hash(name)
    if read(os.path.join(staged, "src")) != digest:
        return Promotion.STALE_SOURCE
    error = measurement_error(staged)
    if error:
        raise ValueError(f"{name}: {error}")
    if set(os.listdir(staged)) != {"stdout.txt", "exit", "src"}:
        raise ValueError(f"{name}: unexpected staged package")
    if any(not os.path.isfile(os.path.join(staged, f)) or os.path.islink(os.path.join(staged, f))
           for f in ("stdout.txt", "exit", "src")):
        raise ValueError(f"{name}: invalid staged member")
    out = os.path.join(GOLDEN, name)
    # This is the current main's guard, even if the old run's import had none.
    if erases_audio(name, os.path.join(out, "stdout.txt"), os.path.join(staged, "stdout.txt")):
        return Promotion.AUDIO_ENDPOINT
    # All policy decisions and validations are complete. A copy failure
    # also aborts the workflow before its detached worktree can be pushed.
    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(staged, out)
    return Promotion.COPIED


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["stale"] and len(a) == 2:
        for f in sorted(os.listdir(a[1])):
            if f.endswith(".exe"):
                n = f[:-4].removeprefix("kikizake_")
                if reference_error(os.path.join(GOLDEN, n), src_hash(n)):
                    print(f[:-4])
    elif a[:1] == ["import"] and len(a) == 2:
        for d in sorted(os.listdir(a[1])):
            run = os.path.join(a[1], d)
            error = measurement_error(run)
            if error:
                sys.exit(f"{d}: {error}")
            n = d.removeprefix("kikizake_")
            out = os.path.join(GOLDEN, n)
            if erases_audio(n, os.path.join(out, "stdout.txt"), os.path.join(run, "stdout.txt")):
                print(f"{n}: measured without an audio endpoint, the recorded answer is kept", file=sys.stderr)
                continue
            shutil.rmtree(out, ignore_errors=True)
            os.makedirs(out)
            shutil.copy(os.path.join(run, "stdout.txt"), out)
            open(os.path.join(out, "exit"), "w").write(read(os.path.join(run, "exit")) + "\n")
            open(os.path.join(out, "src"), "w").write(src_hash(n) + "\n")
            print(n)
    elif a[:1] == ["verify"] and len(a) >= 2:
        suites = a[2:] or sorted(f[:-4] for f in os.listdir(os.path.join(ROOT, "cases")) if f.endswith(".txt"))
        errors = []
        for suite in suites:
            with open(os.path.join(ROOT, "cases", suite + ".txt")) as f:
                case_lines = f.readlines()
            digest = src_hash(suite)
            for arch, skip in [(32, "# x64 only"), (64, "# x86 only")]:
                if any(line.startswith(skip) for line in case_lines):
                    continue
                name = f"{suite}-{arch}"
                error = reference_error(os.path.join(a[1], name), digest)
                if error:
                    errors.append(f"{name}: {error}")
        if errors:
            sys.exit("\n".join(errors))
    elif a[:1] == ["promote"] and len(a) == 4:
        print(int(promote(*a[1:])))
    elif a[:1] == ["erases"] and len(a) == 4:
        sys.exit(0 if erases_audio(*a[1:]) else 1)
    elif a[:1] == ["src"] and len(a) == 2:
        print(src_hash(a[1]))
    else:
        sys.exit(__doc__)
