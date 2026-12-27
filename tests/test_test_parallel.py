#!/usr/bin/env python3
"""tools/ci/test_parallel.py: every test binary runs, and one that fails fails the run."""

import io
import json
import os
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools", "ci"))
import test_parallel


def artifact(name, executable, test):
    return json.dumps({"reason": "compiler-artifact", "target": {"name": name}, "profile": {"test": test},
                       "executable": executable})


def main():
    messages = "\n".join([
        artifact("zeta", "/z", True),
        artifact("kikizake", "/bin", False),
        artifact("lib", None, True),
        "   Compiling something",
        artifact("windows", "/w", True),
    ])
    assert test_parallel.executables(messages) == [("windows", "/w"), ("zeta", "/z")]

    binaries = [("a", "/a"), ("b", "/b"), ("c", "/c")]
    heavy = {"a": None, "b": ("slow",)}
    listing = {"/b": "slow: test\nquick: test\n"}.get
    assert test_parallel.missing(binaries, heavy, listing) == []
    assert test_parallel.missing(binaries, {"gone": None, "b": ("renamed",)}, listing) == ["gone", "b::renamed"]
    assert test_parallel.without_heavy(binaries, heavy, []) == ([("b", "/b"), ("c", "/c")], {"b": ["--exact", "--skip", "slow"]})
    assert test_parallel.without_heavy(binaries, heavy, ["tests/a.rs", "tests/b.rs"]) == (binaries, {})

    assert test_parallel.cargo("push") == test_parallel.CARGO
    assert test_parallel.cargo("pull_request")[-1] == "profile.release.package.kikizake.opt-level=1"

    with tempfile.TemporaryDirectory() as root:
        def script(name, body):
            path = os.path.join(root, name)
            with open(path, "w") as f:
                f.write("#!/bin/sh\n" + body)
            os.chmod(path, 0o755)
            return (name, path)

        passes = script("passes", 'test "$1" = --nocapture && test "$CARGO_MANIFEST_DIR" = "$PWD" && printf ran-passes\n')
        fails = script("fails", "echo ran-fails >&2; exit 101\n")
        killed = script("killed", "kill -9 $$\n")
        out = io.BytesIO()
        assert test_parallel.run([passes, fails, killed], os.path.realpath(root), 2, out) == ["fails", "killed"]
        text = out.getvalue().decode()
        assert "ran-passes\n" in text and "ran-fails\n" in text, text
        assert "test binary fails failed: 101" in text, text
        assert test_parallel.run([passes], os.path.realpath(root), 2, io.BytesIO()) == []


if __name__ == "__main__":
    main()
