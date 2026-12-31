"""Run only changed Windows Rust API integration tests on the existing x64 runner."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys

TARGET = "x86_64-pc-windows-msvc"
# Audited light target: uses windows-sys only, not generated contract bindings.
LIGHT_SUITES = frozenset({"windows_foundation_api"})
PILOT = "tests/windows_foundation_api.rs"
CONTROL = {".github/workflows/test.yml", "tools/ci/native_windows.py",
           "tests/test_native_windows.py"}
# These tests explicitly require x86 and have an existing native x86 step.
X86 = {"tests/windows_nls_character_api.rs", "tests/windows_nls_fold_api.rs",
       "tests/windows_shell_color_api.rs", "tests/windows_tci_api.rs"}
API = re.compile(r"tests/windows_[a-z0-9_]+_api\.rs")
SHA = re.compile(r"[0-9a-f]{40}")
SUMMARY = re.compile(r"test result: ok\. (\d+) passed; (\d+) failed; "
                     r"(\d+) ignored; (\d+) measured; (\d+) filtered out; finished in [0-9.]+s")
START = re.compile(r"running (\d+) tests?")


def select(paths):
    paths = set(paths)
    selected = {p for p in paths if API.fullmatch(p)} - X86
    if paths & CONTROL:
        selected.add(PILOT)
    return sorted(selected), sorted(paths & X86)


def changed(root, event, base, pr_head):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root)
    if event not in ("pull_request", "push"):
        return None
    if not SHA.fullmatch(base or "") or base == "0" * 40:
        raise ValueError("missing or invalid change base")
    if event == "pull_request":
        parents = git("rev-list", "--parents", "-n", "1", "HEAD").decode().split()
        if len(parents) != 3 or parents[1] != base or parents[2] != pr_head:
            raise ValueError("checkout is not the event's exact merge commit")
    else:
        subprocess.run(["git", "fetch", "--no-tags", "--depth=1", "origin", base],
                       cwd=root, check=True)
    data = git("diff", "--name-only", "-z", "--no-renames", "--diff-filter=AM",
               base, "HEAD", "--")
    return [x.decode("utf-8") for x in data.split(b"\0") if x]


def targets(root, paths, metadata):
    packages = [p for p in metadata["packages"]
                if Path(p["manifest_path"]).resolve() == (root / "Cargo.toml").resolve()]
    if len(packages) != 1:
        raise ValueError("root Cargo package not unique")
    package = packages[0]
    result = {}
    for path in paths:
        matches = [t for t in package["targets"]
                   if t["kind"] == ["test"] and t["test"]
                   and Path(t["src_path"]).resolve() == (root / path).resolve()]
        if len(matches) != 1 or matches[0]["name"] != Path(path).stem:
            raise ValueError(f"not a unique integration test target: {path}")
        name = matches[0]["name"]
        if name in LIGHT_SUITES:
            features = package.get("features", {})
            if (matches[0].get("required-features")
                    or features.get("default") != ["contract-bindings"]
                    or features.get("contract-bindings") != ["win32-contract-bindings/generated"]):
                raise ValueError(f"light native test has incompatible Cargo features: {name}")
        result[name] = (root / path).resolve()
    return package["id"], result


def verify_output(output, status):
    lines = [line.strip() for line in output.splitlines() if line.strip()]
    starts = [START.fullmatch(line) for line in lines]
    starts = [m for m in starts if m]
    summaries = [SUMMARY.fullmatch(line) for line in lines]
    summaries = [m for m in summaries if m]
    if status or len(starts) != 1 or len(summaries) != 1 or not SUMMARY.fullmatch(lines[-1] if lines else ""):
        raise ValueError("native test did not produce one successful terminal summary")
    passed, failed, ignored, measured, filtered = map(int, summaries[0].groups())
    if not passed or failed or measured or filtered or int(starts[0][1]) != passed + ignored:
        raise ValueError("native test ran zero tests, filtered tests, or inconsistent counts")
    return passed, ignored


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--event", required=True)
    parser.add_argument("--base", default="")
    parser.add_argument("--pr-head", default="")
    args = parser.parse_args()
    root = Path.cwd()
    paths = changed(root, args.event, args.base, args.pr_head)
    if paths is None:
        print("native changed-suite selection is not applicable to this event")
        return
    chosen, x86 = select(paths)
    print("native x86 suites handled by existing x86 gate:", x86)
    print("native x64 suites selected:", chosen)
    if not chosen:
        return
    if os.name != "nt":
        raise ValueError("native x64 API tests require Windows")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"], cwd=root))
    _, selected = targets(root, chosen, metadata)
    subprocess.run(["rustup", "target", "add", TARGET], cwd=root, check=True)
    for name in selected:
        run_suite(root, name)


def run_suite(root, name):
    # Let Cargo retain the test cwd, runner, DLL search paths and runtime environment.
    if not API.fullmatch(f"tests/{name}.rs"):
        raise ValueError(f"not a native API test name: {name}")
    light = name in LIGHT_SUITES
    print(f"native x64 {name}: {'light' if light else 'default'} Cargo features")
    cmd = ["cargo", "test", "--locked", "-p", "kikizake", "--target", TARGET]
    if light:
        cmd.append("--no-default-features")
    cmd += ["--test", name, "--", "--format", "terse", "--color", "never"]
    ran = subprocess.run(cmd, cwd=root, stdout=subprocess.PIPE,
                         text=True, encoding="utf-8", errors="replace")
    print(ran.stdout, end="")
    passed, ignored = verify_output(ran.stdout, ran.returncode)
    print(f"native x64 {name}: {passed} passed, {ignored} ignored")
    return passed, ignored



if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as exc:
        sys.exit(str(exc))

