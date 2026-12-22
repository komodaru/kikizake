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
    return coverage(
        (show(revision, path) for path in paths if path.endswith(".txt") and path != "spec/laws.txt"),
        show(revision, "spec/laws.txt"),
    )


def coverage(documents, laws):
    settled = set()
    for document in documents:
        for line in document.splitlines():
            fields = line.partition(" | ")[0].split()
            if len(fields) == 2 and fields[1] in {"doc", "measured"} and " | " in line:
                settled.add(fields[0])
    formal = set()
    backends = set()
    for line in laws.splitlines():
        fields = line.partition(" | ")[0].split()
        if len(fields) < 3 or fields[0].startswith("#") or "native_case_matrix" in fields[0]:
            continue
        kind = fields[1]
        if kind in {"exhaustive", "kani", "tla", "lean"}:
            formal.update(fields[2:])
        if kind in {"kani", "tla", "lean"}:
            backends.update((clause, kind) for clause in fields[2:])
    return settled - formal, settled & formal, backends


def undocumented_exhaustive(laws):
    """The exhaustive laws without a finite-domain record: `<file>::<test>` keys. The record is
    what the enumeration actually covers; without it the gap against the clause's own domain is
    invisible."""
    missing = set()
    for line in laws.splitlines():
        if line.startswith("#") or not line.strip():
            continue
        body, _, domain = line.partition(" | ")
        fields = body.split()
        if len(fields) >= 2 and fields[1] == "exhaustive" and not domain.strip():
            missing.add(fields[0])
    return missing


def domain_regressions(before_laws, after_laws):
    """Existing debt is grandfathered, but a new or renamed exhaustive law must record the finite
    domain it enumerates."""
    for key in sorted(undocumented_exhaustive(after_laws) - undocumented_exhaustive(before_laws)):
        yield f"{key}: exhaustive law without a finite-domain record"


def proof_regressions(before, after):
    """Renaming a test is fine. Removing a clause or its last proof in a backend loses coverage."""
    _, proven, backends = before
    _, still_proven, remaining = after
    for clause in sorted(proven - still_proven):
        yield f"{clause}: settled clause or formal evidence removed"
    for clause, kind in sorted(backends - remaining):
        yield f"{clause}: last {kind} proof removed"


def entries(text):
    return {line.strip() for line in text.splitlines() if line.strip() and not line.startswith("#")}


def regressions(gaps, base, current):
    for clause in sorted(entries(current("unproven")) - gaps):
        yield f"{clause}: new formal gap"
    for row in sorted(entries(current("unresolved")) - entries(base("unresolved"))):
        yield f"{row}: new unresolved entry"
    # A new settled clause must also reach the model over its stated domain.
    old = dict(row.split() for row in entries(base("sampled")))
    reach = {"spec-only": 0, "sampled": 1, "every": 2}
    for row in sorted(entries(current("sampled"))):
        clause, now = row.split()
        before = old.get(clause, "every")
        if reach[now] < reach[before]:
            yield f"{clause}: implementation reach {before} -> {now}"


CASE_LEDGER = "tests/fixtures/unmodeled.tsv"


UNSTABLE = "spec/unstable.txt"


def unstable(text):
    """The cases whose answer Windows itself changes from run to run, each with its evidence."""
    return {name for name, *evidence in map(str.split, entries(text)) if evidence}


def case_regressions(before, after, recorded, unstable):
    """Adding a recording may expose a new gap. Existing answers cannot be withdrawn, except one
    that Windows does not give twice: the model answered it by chance."""
    for row in sorted(entries(after) - entries(before)):
        suite, arch, case = row.split("\t")
        if case in recorded(suite, arch) and case not in unstable:
            yield f"{suite}-{arch} {case}: previously modeled case now unmodeled"


def check_cases(revision):
    files = subprocess.check_output(
        ["git", "ls-tree", "--name-only", revision, CASE_LEDGER, "golden/"], encoding="utf-8"
    ).splitlines()
    if CASE_LEDGER not in files:
        return []  # first revision with the case ledger
    suites = {}

    def recorded(suite, arch):
        if f"golden/{suite}-{arch}" not in files:
            return set()
        if suite not in suites:
            text = show(revision, f"cases/{suite}.txt")
            suites[suite] = {line.split()[1] for line in text.splitlines() if line.startswith("case ")}
        return suites[suite]

    return case_regressions(
        show(revision, CASE_LEDGER),
        Path(CASE_LEDGER).read_text(encoding="utf-8"),
        recorded,
        unstable(Path(UNSTABLE).read_text(encoding="utf-8")),
    )


if __name__ == "__main__":
    revision = sys.argv[1]
    before = previous_coverage(revision)
    after = coverage(
        (path.read_text(encoding="utf-8") for path in Path("spec").glob("*.txt") if path.name != "laws.txt"),
        Path("spec/laws.txt").read_text(encoding="utf-8"),
    )
    errors = list(proof_regressions(before, after))
    errors.extend(domain_regressions(
        show(revision, "spec/laws.txt"), Path("spec/laws.txt").read_text(encoding="utf-8")
    ))
    errors.extend(check_cases(revision))
    errors.extend(regressions(
        before[0],
        lambda name: show(revision, f"spec/{name}.txt"),
        lambda name: Path(f"spec/{name}.txt").read_text(encoding="utf-8"),
    ))
    if errors:
        sys.exit("Coverage regressions relative to the base revision:\n" + "\n".join(errors))
