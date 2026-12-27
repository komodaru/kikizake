"""Build the optional local x86 legacy API view from an existing supplement."""

import argparse
import csv
import json
import re
from pathlib import Path

import legacy
from legacy_observed import RETURN


DEFAULT = Path(__file__).resolve().parents[2] / "target/supplement-x86"
SUITES = {
    "directdraw": "ddraw", "direct3d-1-7": "d3d7",
    "desktop-gl-1.1": "opengl", "wgl-core": "opengl",
}
RESULTS = {
    "directdraw": r"ret [0-9a-fA-F]{8}",
    "direct3d-1-7": r"d3ddev (?:ok|hr [0-9a-fA-F]{8})",
    "desktop-gl-1.1": RETURN["glerr"],
    "wgl-core": RETURN["glcur"] + "|" + RETURN["glrelease"],
}


def records(directory, name, columns):
    with (directory / name).open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.reader(stream, strict=True)
        if next(reader, None) != columns.split():
            raise ValueError(f"unexpected header in {name}")
        seen = set()
        for row in reader:
            if len(row) != len(columns.split()) or row[0] in seen:
                raise ValueError(f"invalid or duplicate row in {name}")
            seen.add(row[0])
            yield row


def reference(case, path, prefix):
    if not re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_.-]*", case):
        raise ValueError("invalid legacy case")
    if not re.fullmatch(re.escape(prefix) + r"#L[1-9][0-9]*", path):
        raise ValueError("invalid legacy line reference")


def read(directory):
    sha = (directory / "commit.txt").read_text(encoding="ascii").strip()
    if not re.fullmatch("[0-9a-f]{40}", sha):
        raise ValueError("invalid legacy commit")
    verified = {}
    for suite, arch, status, detail in records(
        directory, "legacy-windows-inputs.csv", "suite arch status source_sha256_or_reason"
    ):
        if arch != "32" or status not in ("same source", "unverified"):
            raise ValueError("invalid legacy recording status")
        verified[suite] = status == "same source"
        if verified[suite] and not re.fullmatch("[0-9a-f]{64}", detail):
            raise ValueError("invalid legacy recording digest")
        # Failure messages may contain local paths. Only the status is displayed.
    if set(verified) != set(SUITES.values()):
        raise ValueError("unexpected legacy suite inventory")

    evidence = {}
    for key, arch, case, path, result in records(
        directory, "legacy-windows-evidence.csv", "id arch case golden result"
    ):
        scope = key.partition(":")[0]
        if scope not in SUITES or arch != "32" or not verified[SUITES[scope]]:
            raise ValueError("unverified legacy result")
        reference(case, path, f"golden/{SUITES[scope]}-32/stdout.txt")
        if not re.fullmatch(RESULTS[scope], result):
            raise ValueError("unexpected legacy result")
        evidence[key] = [case, path, result]

    groups = {scope: [] for scope in SUITES}
    for key, scope, iface, name, status, case, path, observed, digest in records(
        directory, "legacy-test-presence.csv",
        "id scope interface name status sample_case case_source observed_x86 source_sha256"
    ):
        label = ".".join(filter(None, (iface, name)))
        if scope not in SUITES or key != f"{scope}:{label}" or not all(
            re.fullmatch(r"[A-Za-z_]\w*", part, re.ASCII) for part in ([iface, name] if iface else [name])
        ):
            raise ValueError("invalid legacy identity")
        if digest != legacy.PINS[legacy.GROUPS[scope]][1]:
            raise ValueError("unexpected legacy declaration pin")
        result = evidence.pop(key, None)
        if observed != ("yes" if result else ""):
            raise ValueError("legacy observation disagrees with evidence")
        if status == "declared":
            reference(case, path, f"cases/{SUITES[scope]}.txt")
        elif status != "no mapped declaration" or case or path or result:
            raise ValueError("invalid legacy declaration")
        groups[scope].append([label, case, path, result])
    if evidence or not all(groups.values()):
        raise ValueError("orphan evidence or missing legacy inventory")
    return {"sha": sha, "groups": groups, "verified": {s: verified[v] for s, v in SUITES.items()}}


def generate(directory):
    data = json.dumps(read(directory), ensure_ascii=False).replace("<", r"\u003c")
    page = Path(__file__).with_suffix(".html").read_text(encoding="utf8")
    (directory / "legacy.html").write_text(page.replace("/*LEGACY*/", data), encoding="utf8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, nargs="?", default=DEFAULT)
    generate(parser.parse_args().directory)
