"""Compare proof coverage and implementation reach against the base revision."""
from pathlib import Path
import subprocess
import sys


def show(revision, path):
    return subprocess.check_output(["git", "show", f"{revision}:{path}"], encoding="utf-8")


def previous_coverage(revision):
    paths = subprocess.check_output(
        ["git", "ls-tree", "--name-only", revision, "spec/"], encoding="utf-8"
    ).splitlines()
    settled = set()
    for path in paths:
        if not path.endswith(".txt"):
            continue
        for line in show(revision, path).splitlines():
            fields = line.partition(" | ")[0].split()
            if len(fields) == 2 and fields[1] in {"doc", "measured"} and " | " in line:
                settled.add(fields[0])
    formal = set()
    for line in show(revision, "spec/laws.txt").splitlines():
        fields = line.split()
        if fields and not line.startswith("#") and fields[1] in {"exhaustive", "kani", "tla", "lean"}:
            # Recorded-case comparison matrices were misclassified as exhaustive before the
            # native evidence kind existed; never count them as formal in the baseline either.
            if "native_case_matrix" not in fields[0]:
                formal.update(fields[2:])
    return settled - formal, settled & formal


def entries(text):
    return {line.strip() for line in text.splitlines() if line.strip() and not line.startswith("#")}


def regressions(gaps, proven, base, current):
    for clause in sorted(entries(current("unproven")) - gaps):
        yield f"{clause}: new formal gap"
    for row in sorted(entries(current("unresolved")) - entries(base("unresolved"))):
        yield f"{row}: new unresolved entry"
    # A newly proved clause may start with a sampled or specification-only law.
    # Once it has a stronger link to Rust, editing the ledger cannot weaken it.
    old = dict(row.split() for row in entries(base("sampled")))
    reach = {"spec-only": 0, "sampled": 1, "every": 2}
    for row in sorted(entries(current("sampled"))):
        clause, now = row.split()
        before = old.get(clause, "every")
        if clause in proven and reach[now] < reach[before]:
            yield f"{clause}: implementation reach {before} -> {now}"


if __name__ == "__main__":
    revision = sys.argv[1]
    errors = list(regressions(
        *previous_coverage(revision),
        lambda name: show(revision, f"spec/{name}.txt"),
        lambda name: Path(f"spec/{name}.txt").read_text(encoding="utf-8"),
    ))
    if errors:
        sys.exit("Coverage regressions relative to the base revision:\n" + "\n".join(errors))
