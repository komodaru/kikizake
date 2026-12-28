#!/usr/bin/env python3
"""Same-job coverage report reuse: fresh, matching inputs or the original CLI."""
import os
from pathlib import Path
import subprocess
import tempfile

SCRIPT = Path(__file__).resolve().parents[1] / "tools/ci/coverage_report.sh"

def main():
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        repo = root / "repo"
        repo.mkdir()
        (repo / "golden").mkdir()
        golden = repo / "golden/stdout.txt"
        golden.write_text("recorded\n")
        subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
        subprocess.run(["git", "add", "golden"], cwd=repo, check=True)
        subprocess.run(["git", "-c", "user.name=test", "-c", "user.email=test@example.invalid",
                        "commit", "-qm", "fixture"], cwd=repo, check=True)
        runner = root / "runner temp"
        runner.mkdir()
        bin_dir = root / "bin"
        bin_dir.mkdir()
        cargo = bin_dir / "cargo"
        cargo.write_text('#!/bin/sh\n[ "$*" = "run -q --release -- coverage" ] || exit 9\nprintf "fallback\\n"\nexit "${FAKE_CARGO_STATUS:-0}"\n')
        cargo.chmod(0o700)
        env = dict(os.environ, PATH=str(bin_dir) + os.pathsep + os.environ["PATH"],
                   RUNNER_TEMP=str(runner), GITHUB_EVENT_NAME="push")
        env.pop("KIKIZAKE_GOLDEN", None)

        def call(*args, environment=env):
            return subprocess.run(["bash", SCRIPT, *map(str, args)], cwd=repo,
                                  env=environment, capture_output=True, check=False)

        def output(*args, environment=env):
            result = call(*args, environment=environment)
            assert result.returncode == 0, result.stderr
            return result.stdout

        first = call("prepare")
        assert first.returncode == 0 and first.stdout
        path = Path(first.stdout.decode().strip())
        assert path.parent.parent == runner and not path.exists()
        assert output("report", path) == b"fallback\n"
        report = b"# Coverage\n\nexact bytes\n"
        path.write_bytes(report)
        assert output("report", path) == report
        # The next preparation does not see the previous report.
        second = call("prepare")
        fresh = Path(second.stdout.decode().strip())
        assert second.returncode == 0 and fresh != path and not fresh.exists()
        assert output("report", fresh) == b"fallback\n"
        # Changed goldens and changed commit identity make an existing report stale.
        golden.write_text("changed\n")
        assert output("report", path) == b"fallback\n"
        assert not output("prepare")
        golden.write_text("recorded\n")
        new = repo / "golden/untracked.txt"
        new.write_text("untracked\n")
        assert output("report", path) == b"fallback\n"
        new.unlink()
        # Even a local/global git ignore must not hide a changed scanner input.
        with (repo / ".git/info/exclude").open("a") as exclude:
            exclude.write("\ngolden/ignored.txt\n")
        ignored = repo / "golden/ignored.txt"
        ignored.write_text("ignored\n")
        assert output("report", path) == b"fallback\n"
        assert not output("prepare")
        ignored.unlink()
        head = path.parent / "head"
        original = head.read_text()
        head.write_text("not the current head\n")
        assert output("report", path) == b"fallback\n"
        head.write_text(original)
        assert output("report", path) == report
        override = dict(env, KIKIZAKE_GOLDEN="")
        assert not output("prepare", environment=override)
        assert output("report", path, environment=override) == b"fallback\n"
        assert not output("prepare", environment=dict(env, GITHUB_EVENT_NAME="pull_request"))
        failed = call("report", fresh, environment=dict(env, FAKE_CARGO_STATUS="7"))
        assert failed.returncode == 7 and failed.stdout == b"fallback\n"

if __name__ == "__main__":
    main()
