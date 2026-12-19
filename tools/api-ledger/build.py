"""Create the offline ledger from a pinned git tree. Python >=3.12, stdlib only."""

import argparse
import csv
import hashlib
import json
import subprocess
import tarfile
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import catalog
import presence
import windows

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
REPORT = ROOT / "target" / "api-ledger"
PIN = json.loads((HERE / "metadata.json").read_text(encoding="utf8"))
VERSION = PIN["version"]
BASE = "https://github.com/komodaru/kikizake/blob/"
TAGS = ["未着手候補", "動的参照候補", "呼び出し候補", "記録要確認", "実機結果あり"]
REVIEWED = {
    "d2d": "0c5bba989b6422f907e475ff53b014e070c5c26c3c643bf9d1f78a706992229a",
    "d3d9": "499b43e2513278496aaf2835e19bb7fbea8cf7adb4cc4b69ff3fe2eddfb43b58",
    "dwrite": "da236504875dc8c8a25400e35e1281761b97452b1c7e93d4095e8e7b2647c01c",
    "ntcase": "ad3a908853d6c5a73ce32382e1262c6891f41ca1fee626d522f93cd3f5452264",
    "ntstr": "d843ee13046be98bb40741edb47fbb360a0aad3051b117109400f0f3cde6988f",
    "opengl": "ea397c72a239dfc2f819a3996ecca6bbc249e45fd6f371d21450b38ea503544f",
    "wic": "9d147018fa59c10d22ba0b28150abb31f302f70eb64dc2663ffd2b87484aaf63",
}


def snapshot(repo, ref, root):
    git = ["git", "--no-optional-locks", "-C", str(repo)]

    def read(*cmd):
        return subprocess.check_output([*git, *cmd]).decode("utf8").strip()

    sha = read("rev-parse", "--verify", "--end-of-options", ref + "^{commit}")
    suites = set(windows.RULES) | {
        line
        for line in read("show", sha + ":spec/calls-suites.txt").splitlines()
        if line and not line.startswith("#")
    }
    paths = ["runner", "calls", "shirusu.rev", "spec/calls-suites.txt", "spec/calls.txt"]
    for suite in sorted(suites):
        path = f"cases/{suite}.txt"
        data = read("show", sha + ":" + path)
        paths.append(path)
        paths.extend(f"golden/{suite}-{arch}" for arch in windows.architectures(data))
    with subprocess.Popen([*git, "archive", sha, *paths], stdout=subprocess.PIPE) as proc:
        with tarfile.open(fileobj=proc.stdout, mode="r|") as files:
            files.extractall(root, filter="data")
        if proc.wait():
            raise RuntimeError("git archive failed")
    return sha


def csv_file(out, name, cols, rows):
    with (out / (name + ".csv")).open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(cols.split())
        for row in rows:
            writer.writerow(
                ["'" + x if isinstance(x, str) and x.startswith(("=", "+", "-", "@")) else x for x in row]
            )


def api_id(k):
    ns, t, name = k
    return (ns + "." if ns else "") + (t + "." if t and t != "Apis" else "") + name


def state(src, modes):
    if {"golden", "same"} & set(modes):
        return 4
    if modes:
        return 3
    if "call" in src or "pointer" in src:
        return 2
    return 1 if "lookup" in src else 0


def generate(root, sha, metadata, out, base=None, legacy_rows=()):
    for suite in windows.RULES:
        if hashlib.sha256((root / "runner" / (suite + ".c")).read_bytes()).hexdigest() != REVIEWED[suite]:
            raise ValueError(f"Review Windows result bindings for changed runner/{suite}.c")
    with metadata.open(encoding="utf8") as f:
        cat = catalog.Catalog(f)
    if len(cat.entries) != PIN["names"] or sum(x[3] for x in cat.entries.values()) != PIN["definitions"]:
        raise ValueError("metadata definition count changed")
    cat.scan(root)
    declared, unknown_declarations = presence.collect(root, cat, windows.RULES)
    evidence, checks, stats = windows.collect(root, cat)
    out.mkdir(exist_ok=True, parents=True)
    modes = defaultdict(lambda: defaultdict(list))
    details = defaultdict(list)
    examples = []
    depth = defaultdict(lambda: defaultdict(set))
    for (k, arch, mode), (num, suite, case, cmd, loc, gold, result, cases) in sorted(evidence.items()):
        modes[k][arch].append(mode)
        depth[k][arch] |= cases
        examples.append((api_id(k), arch, mode, num, len(cases), suite, case, cmd, loc, gold, result))
        details[api_id(k)].append([arch, mode, num, case, cmd, loc, gold, result])
    csv_file(
        out,
        "windows-evidence",
        "id arch mode occurrences cases sample_suite sample_case input record golden sample_result",
        examples,
    )
    csv_file(out, "windows-inputs", "suite_arch cases runner_sha256 stdout_sha256 calls_sha256", checks)
    rows, flat, presence_rows = [], [], []
    groups = defaultdict(Counter)

    def arch_modes(k, a):
        return "+".join(sorted(modes[k][a]))

    for k, (file, dll, export, count) in sorted(cat.entries.items()):
        ns, t, name = k
        group = ns.removeprefix("Windows.Win32.")
        typ = "" if t == "Apis" else t
        kind = "method" if typ else "function"
        src = cat.source.get(k, {})
        loc = src.get("call") or src.get("pointer") or src.get("lookup", "")
        a, b = arch_modes(k, "32"), arch_modes(k, "64")
        both = all(state({}, modes[k][arch]) == 4 for arch in ("32", "64"))
        status = state(src, modes[k]["32"] + modes[k]["64"])
        for scope in ["all", kind, "ns." + group, "family." + group.split(".")[0]]:
            g = groups[scope]
            g["total"] += 1
            g["windows"] += int(status == 4)
            g["declared"] += int(k in declared)
            g["both"] += int(both)
            g["trace"] += int("same" in (modes[k]["32"] + modes[k]["64"]))
            g["golden"] += int("golden" in (modes[k]["32"] + modes[k]["64"]))
            g["any"] += int(status > 0)
            g["source"] += int(bool(src))
            g["call_only"] += int(status == 2)
            g["lookup_only"] += int(status == 1)
            g["partial_only"] += int(status == 3)
            g["no_hit"] += int(status == 0)
        rows.append([group, typ, name, dll, status, a, b, loc, count, declared.get(k)])
        presence_rows.append([
            api_id(k), kind, ns, typ, name, dll,
            "declared" if k in declared else "no mapped declaration", *declared.get(k, ("", "")),
        ])
        flat.append([
            api_id(k), kind, ns, typ, name, dll, export, count, TAGS[status], a, b,
            len(depth[k]["32"]), len(depth[k]["64"]), loc, file, sha,
        ])
    csv_file(
        out,
        "windows-api",
        "id kind namespace interface name dll entry_point definitions status x86 x64 x86_cases x64_cases runner metadata commit",
        flat,
    )
    csv_file(
        out,
        "unmapped",
        "symbol reason source x86 x64",
        (
            (s, reason, loc, arch_modes(("", "", s), "32"), arch_modes(("", "", s), "64"))
            for s, (reason, loc) in sorted(cat.extra.items())
        ),
    )
    csv_file(out, "test-presence", "id kind namespace interface name dll status sample_case case_source", presence_rows)
    csv_file(
        out, "unmapped-test-declarations", "symbol reason sample_case case_source",
        ((symbol, *sample) for symbol, sample in sorted(unknown_declarations.items())),
    )
    cols = "total windows both trace golden source any call_only lookup_only partial_only no_hit declared"
    csv_file(
        out,
        "coverage",
        "scope " + cols + " windows_pct any_pct declared_pct",
        (
            (
                k,
                *(v[x] for x in cols.split()),
                round(100 * v["windows"] / v["total"], 5),
                round(100 * v["any"] / v["total"], 5),
                round(100 * v["declared"] / v["total"], 5),
            )
            for k, v in sorted(groups.items())
        ),
    )
    distribution = Counter()
    for k in cat.entries:
        if state(cat.source.get(k, {}), modes[k]["32"] + modes[k]["64"]) != 4:
            continue
        n = len(depth[k]["32"] | depth[k]["64"])
        distribution["1" if n == 1 else "2-4" if n <= 4 else "5+"] += 1
    summary = dict(
        commit=sha,
        metadata=VERSION,
        unmapped_candidates=len(cat.extra),
        unmapped_test_declarations=len(unknown_declarations),
        groups=groups,
        behavioral_depth=distribution,
        trace_quality=stats,
        inspected_arch_suites=len(checks),
    )
    (out / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf8")
    page = (HERE / "view.html").read_text(encoding="utf8")
    payload = json.dumps(
        dict(rows=rows, tags=TAGS, details=details, version=VERSION, sha=sha, base=BASE + sha + "/", legacy=legacy_rows),
        ensure_ascii=False,
        separators=(",", ":"),
    ).replace("<", r"\u003c")
    (out / "index.html").write_text(page.replace("/*LEDGER*/", payload), encoding="utf8")
    lines = [
        "## Win32 API coverage",
        "",
        f"Win32Metadata {VERSION} · kikizake {sha[:12]} · {len(checks)} suite / architecture pairs",
        "",
        "| Scope | API names | Windows results | Both architectures | Including source candidates | No match |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for scope in ("all", "function", "method", "family.Graphics", "ns.Graphics.Gdi"):
        g = groups[scope]
        pct = 100 * g["windows"] / g["total"]
        lines.append(
            f"| {scope} | {g['total']:,} | {g['windows']:,} ({pct:.3f}%) | "
            f"{g['both']:,} | {g['any']:,} | {g['no_hit']:,} |"
        )
    lines += [
        "",
        "| Behavioral depth | APIs |",
        "|---|---:|",
        f"| observed in 1 distinct case | {distribution['1']:,} |",
        f"| observed in 2-4 distinct cases | {distribution['2-4']:,} |",
        f"| observed in 5 or more distinct cases | {distribution['5+']:,} |",
        "",
        "Windows results count names with at least one attributed observation. The behavioral "
        "depth counts the distinct recorded cases exercising each observed name (either "
        "architecture, x86_cases and x64_cases in windows-api.csv): an observation rate says "
        "nothing about how much of a name's behavior the recordings cover, and neither figure "
        "measures model agreement or proof coverage.",
        f"The **windows-api-ledger** artifact includes the offline index, CSV files and "
        f"{len(cat.extra)} unmapped candidates outside the denominator.",
    ]
    lines += [
        "",
        "## API test presence (declared cases)",
        "",
        "| Scope | API names | Declared | No mapped declaration |",
        "|---|---:|---:|---:|",
    ]
    for scope in ("all", "function", "method", "family.Graphics", "ns.Graphics.Gdi"):
        g = groups[scope]
        pct = 100 * g["declared"] / g["total"]
        lines.append(
            f"| {scope} | {g['total']:,} | {g['declared']:,} ({pct:.3f}%) | {g['total'] - g['declared']:,} |"
        )
    lines += [
        "",
        "Presence counts case instructions with an explicit API mapping, not Windows results, "
        "passing tests, or the amount of behavior covered. Missing mappings are unknown, not "
        "proof that tests are absent. The denominator is the pinned SDK metadata above.",
        f"Inspect every name in **test-presence.csv** and the {len(unknown_declarations):,} "
        "ambiguous or out-of-inventory symbols in **unmapped-test-declarations.csv**.",
    ]
    report = "\n".join(lines) + "\n"
    print(report)
    (out / "summary.md").write_text(report, encoding="utf8")
    observed = sorted(
        f"{api_id(k)} {arch}"
        for k, by_arch in modes.items()
        if k in cat.entries
        for arch, kinds in by_arch.items()
        if state({}, kinds) == 4
    )
    (out / "observed.txt").write_text("\n".join(observed) + "\n", encoding="utf8")
    check_floor(observed, (HERE / "observed.txt").read_text(encoding="utf8").splitlines())
    if base is not None:
        try:
            before = subprocess.check_output(
                ["git", "--no-optional-locks", "-C", str(ROOT), "show", base + ":tools/api-ledger/observed.txt"],
                stderr=subprocess.DEVNULL,
                encoding="utf8",
            ).splitlines()
        except subprocess.CalledProcessError:
            print(f"note: no observed.txt at the base revision {base[:12]}; the floor starts here")
        else:
            check_floor(observed, before)


def check_floor(observed, required):
    lost = sorted(set(required) - set(observed))
    if lost:
        raise ValueError("Lost Windows observations:\n" + "\n".join(lost))


if __name__ == "__main__":
    import sys

    if sys.argv[1:2] == ["external"]:
        import external

        sys.exit(external.main(sys.argv[2:]))
    parser = argparse.ArgumentParser()
    parser.add_argument("--metadata", type=Path, required=True)
    parser.add_argument("--base", help="base revision whose Windows observations must survive")
    parser.add_argument("--legacy", action="store_true", help="include legacy-view.json from this commit")
    a = parser.parse_args()
    with tempfile.TemporaryDirectory() as d:
        sha = snapshot(ROOT, "HEAD", Path(d))
        legacy_rows = ()
        if a.legacy:
            result = json.loads((REPORT / "legacy-view.json").read_text(encoding="utf8"))
            if result["commit"] != sha:
                raise ValueError("legacy catalog belongs to another commit")
            legacy_rows = result["rows"]
        generate(Path(d), sha, a.metadata, REPORT, a.base, legacy_rows)
