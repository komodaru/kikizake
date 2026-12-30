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

    # Empty Windows crates may be omitted from a Linux PR build, never a changed
    # crate, a nested/ambiguous cfg, or an unknown target/workspace configuration.
    with tempfile.TemporaryDirectory() as root:
        from pathlib import Path
        from collections import Counter
        r = Path(root)
        (r / "tests").mkdir()
        (r / "src").mkdir()
        pkg = {"id": "root", "manifest_path": str(r / "Cargo.toml"), "targets": []}

        def target(name, kind, relative, source=""):
            path = r / relative
            path.write_text(source, encoding="utf-8")
            row = {"name": name, "kind": [kind], "test": True, "src_path": str(path)}
            pkg["targets"].append(row)
            return row

        lib = target("kikizake", "lib", "src/lib.rs")
        binary = target("kikizake", "bin", "src/main.rs")
        empty = target("windows_empty", "test", "tests/windows_empty.rs", "// header\n#![cfg(windows)]\n")
        changed = target("windows_changed", "test", "tests/windows_changed.rs", "#![cfg(windows)]\n")
        x86 = target("windows_x86", "test", "tests/windows_x86.rs", '#![cfg(all(windows, target_arch = "x86"))]\n')
        mixed = target("windows_mixed", "test", "tests/windows_mixed.rs", "#![cfg(any(windows, unix))]\n")
        nested = target("windows_nested", "test", "tests/windows_nested.rs", "mod nested {\n#![cfg(windows)]\n}\n")
        commented = target("windows_comment", "test", "tests/windows_comment.rs", "/*\n#![cfg(windows)]\n*/\n")
        other = target("other", "test", "tests/other.rs", "#![cfg(windows)]\n")
        meta = {"packages": [pkg], "workspace_default_members": ["root"]}
        selectors, expected, omitted = test_parallel.pr_test_targets(meta, root, ["tests/windows_changed.rs"])
        held = [lib, binary, changed, mixed, nested, commented, other]
        assert omitted == ["windows_empty", "windows_x86"]
        assert selectors == ["--lib", "--bin", "kikizake", "--test", "windows_changed", "--test", "windows_mixed", "--test", "windows_nested", "--test", "windows_comment", "--test", "other"]
        assert expected == Counter(test_parallel.target_key(t) for t in held)
        messages = "\n".join(json.dumps({"reason": "compiler-artifact", "target": t,
                                         "profile": {"test": True}, "executable": "/bin/test"}) for t in held)
        assert test_parallel.built_test_targets(messages) == expected
        assert test_parallel.built_test_targets(messages + "\n" + messages.splitlines()[0]) != expected
        assert test_parallel.pr_test_targets(meta, root, ["Cargo.lock"]) is None
        assert test_parallel.pr_test_targets(meta, root, [".cargo/config.toml"]) is None
        assert test_parallel.pr_test_targets({**meta, "workspace_default_members": ["root", "other"]}, root, []) is None
        mixed["required-features"] = ["optional"]
        assert test_parallel.pr_test_targets(meta, root, []) is None
        del mixed["required-features"]
        target("extra", "example", "src/example.rs")
        assert test_parallel.pr_test_targets(meta, root, []) is None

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
