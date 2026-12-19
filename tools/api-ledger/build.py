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
    "d3d9draw": "af80dad94b0174e2da1f84433143184fbf55e6fd434ef39f49f74bf771053823",
    "d3d9video": "af80dad94b0174e2da1f84433143184fbf55e6fd434ef39f49f74bf771053823",
    "d3d11": "2c10383a4295f42054fc86571c875d4ee80c45ebed091f1692c1a197d1dbbccb",
    "d3d12": "c1d90d7a781e17fd0899e7e359ba34ca8445e3fa4c1141dc949c321948262ad3",
    "d3dres": "6ac7d289cf336414b004ce6eb99d4352e9f137c1af485baf91299c1b5166f4ec",
    "d3dx9": "bdeb56a67ab15064ba815e46ceb45fca03877ab5f686b954ffce786e110f2f7d",
    "d3dsync": "db51013d98a0587ff203b683de3c0eae995e8f7217ee595e28d5ea2fb2599e49",
    "dwrite": "da236504875dc8c8a25400e35e1281761b97452b1c7e93d4095e8e7b2647c01c",
    "ntcase": "ad3a908853d6c5a73ce32382e1262c6891f41ca1fee626d522f93cd3f5452264",
    "ntstr": "d843ee13046be98bb40741edb47fbb360a0aad3051b117109400f0f3cde6988f",
    "opengl": "ea397c72a239dfc2f819a3996ecca6bbc249e45fd6f371d21450b38ea503544f",
    "wic": "9d147018fa59c10d22ba0b28150abb31f302f70eb64dc2663ffd2b87484aaf63",
    "wicimage": "6293c6b0d55126786928398657d390763253748dadc9582e7953fab1cb079a4c",
}

# Suites whose operations live in another module (the executor links every module).
RUNNER = {
    **{suite: "d2d" for suite in windows.D2D_SUITES},
    "d3d9video": "d3d9draw",
    "d3dx9load": "d3dx9",
    "d3d10draw": "d3dres",
    "d3d10res": "d3dres",
    "d3d11draw": ("d3dres", "d3d11"),
    "d3d11res": ("d3dres", "d3d11"),
    "d3d11dxgi": ("d3dsync", "d3d11", "d3dres"),
    "d3d12rm": "d3d12",
    "wicpalette": "wicimage",
}

# Explicit API calls made by the native integration tests. This is a source
# inventory, not execution evidence: optional DLLs and exports may be absent at
# runtime. Keep support APIs such as LoadLibrary/GetProcAddress out of scope.
NATIVE_API_TESTS = {
    "tests/windows_dxc_api.rs": {
        "dxc_compiler3_compile_returns_a_successful_object_blob": """
            DxcCreateInstance IDxcCompiler3_Compile IDxcOperationResult_GetStatus
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
        """,
    },
    "tests/windows_dxc_utils_api.rs": {
        "dxc_utils_create_and_convert_encoded_blobs": """
            DxcCreateInstance IDxcUtils_CreateBlob IDxcUtils_GetBlobAsUtf16
        """,
    },
    "tests/windows_dxc_pdb_api.rs": {
        "dxc_pdb_utils2_reads_compiler_metadata": """
            DxcCreateInstance IDxcCompiler3_Compile IDxcOperationResult_GetStatus
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
            IDxcPdbUtils2_Load IDxcPdbUtils2_GetSourceCount IDxcPdbUtils2_GetTargetProfile
            IDxcPdbUtils2_GetEntryPoint IDxcPdbUtils2_IsFullPDB
            IDxcPdbUtils_Load IDxcPdbUtils_GetSourceCount IDxcPdbUtils_GetSource
            IDxcPdbUtils_GetSourceName IDxcPdbUtils_GetFlagCount IDxcPdbUtils_GetFlag
            IDxcPdbUtils_GetArgCount IDxcPdbUtils_GetArg IDxcPdbUtils_GetArgPairCount
            IDxcPdbUtils_GetArgPair IDxcPdbUtils_GetDefineCount IDxcPdbUtils_GetDefine
            IDxcPdbUtils_GetTargetProfile IDxcPdbUtils_GetEntryPoint IDxcPdbUtils_GetMainFileName
            IDxcPdbUtils_GetHash IDxcPdbUtils_GetName IDxcPdbUtils_GetVersionInfo
            IDxcPdbUtils_IsFullPDB IDxcVersionInfo_GetVersion
            IDxcBlobWide_GetStringPointer IDxcBlobWide_GetStringLength
            IDxcPdbUtils_SetCompiler IDxcPdbUtils_CompileForFullPDB IDxcPdbUtils_OverrideArgs
            IDxcPdbUtils_OverrideRootSignature IDxcPdbUtils_GetFullPDB
        """,
    },
}

# Test sources may use a newer SDK header spelling than the pinned metadata
# package. Keep these source-to-catalog name aliases explicit and one-way.
NATIVE_API_ALIASES = {
    "IDxcUtils_GetBlobAsUtf16": "IDxcUtils_GetBlobAsWide",
    "IDxcBlobWide_GetStringPointer": "IDxcBlobUtf16_GetStringPointer",
    "IDxcBlobWide_GetStringLength": "IDxcBlobUtf16_GetStringLength",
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
    paths = ["runner", "calls", "shirusu.rev", "spec/calls-suites.txt"]
    for source in sorted(NATIVE_API_TESTS):
        if subprocess.run(
            [*git, "cat-file", "-e", f"{sha}:{source}"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode == 0:
            paths.append(source)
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


def test_presence(cat):
    """Return reviewed case rules and explicitly registered native API test calls."""
    rows = []
    for suite, rules in sorted(windows.RULES.items()):
        for rule in rules:
            test_name, selector, symbols = rule[:3]
            for symbol in symbols.split():
                matches = cat.resolve(symbol)
                key = next(iter(matches)) if len(matches) == 1 else None
                rows.append(
                    (
                        api_id(key) if key else "",
                        symbol,
                        "windows-case",
                        f"cases/{suite}.txt",
                        suite,
                        test_name,
                        selector,
                        "resolved" if key else "ambiguous" if matches else "unmapped",
                    )
                )

    for source, tests in sorted(NATIVE_API_TESTS.items()):
        for test_name, symbols in sorted(tests.items()):
            for symbol in symbols.split():
                catalog_symbol = NATIVE_API_ALIASES.get(symbol, symbol)
                matches = cat.resolve(catalog_symbol)
                if len(matches) != 1:
                    found = ", ".join(sorted(api_id(key) for key in matches)) or "no catalog match"
                    raise ValueError(
                        f"Native API test registry {source} {symbol} "
                        f"(catalog name {catalog_symbol}): {found}"
                    )
                rows.append(
                    (
                        api_id(next(iter(matches))),
                        symbol,
                        "native-integration",
                        source,
                        "",
                        test_name,
                        "",
                        "resolved",
                    )
                )
    return rows


def test_sources_by_api(presence, root):
    """Group test-presence entries by catalog API and distinct source file."""
    grouped = defaultdict(dict)
    for api, symbol, source_type, source, suite, test_name, selector, resolution in presence:
        if not api:
            continue
        item = grouped[api].setdefault(
            source,
            {
                "source": source,
                "source_type": source_type,
                "link": source if (root / source).is_file() else "",
                "tests": [],
            },
        )
        detail = {
            "suite": suite,
            "test_name": test_name,
            "selector": selector,
            "symbol": symbol,
        }
        if detail not in item["tests"]:
            item["tests"].append(detail)
    return {
        api: [
            {
                **source,
                "tests": sorted(
                    source["tests"],
                    key=lambda x: (x["suite"], x["test_name"], x["selector"], x["symbol"]),
                ),
            }
            for _, source in sorted(sources.items())
        ]
        for api, sources in grouped.items()
    }


def state(src, modes):
    if {"golden", "same"} & set(modes):
        return 4
    if modes:
        return 3
    if "call" in src or "pointer" in src:
        return 2
    return 1 if "lookup" in src else 0


def generate(root, sha, metadata, out, base=None):
    for suite in windows.RULES:
        modules = RUNNER.get(suite, suite)
        if isinstance(modules, str):
            modules = (modules,)
        reviewed = REVIEWED.get(suite)
        for module in modules:
            expected = reviewed.get(module) if isinstance(reviewed, dict) else reviewed
            expected = expected or REVIEWED.get(module)
            if expected is None:
                raise ValueError(f"Review Windows result bindings for runner/{module}.c")
            if hashlib.sha256((root / "runner" / (module + ".c")).read_bytes()).hexdigest() != expected:
                raise ValueError(f"Review Windows result bindings for changed runner/{module}.c")
    with metadata.open(encoding="utf8") as f:
        cat = catalog.Catalog(f)
    if len(cat.entries) != PIN["names"] or sum(x[3] for x in cat.entries.values()) != PIN["definitions"]:
        raise ValueError("metadata definition count changed")
    cat.scan(root)
    evidence, checks, stats = windows.collect(root, cat)
    presence = test_presence(cat)
    presence_sources = test_sources_by_api(presence, root)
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
    csv_file(
        out,
        "windows-inputs",
        "suite_arch input_cases output_cases eligible_complete_cases exit_status "
        "excluded_crash_case unrun_input_cases runner_sha256 stdout_sha256 calls_sha256",
        checks,
    )
    csv_file(
        out,
        "api-tests",
        "id symbol source_type source suite test_name selector resolution",
        presence,
    )
    presence_summary = {
        "rows": len(presence),
        "resolved_api_names": len({r[0] for r in presence if r[0]}),
        "case_rows": sum(r[2] == "windows-case" for r in presence),
        "case_api_names": len({r[0] for r in presence if r[2] == "windows-case" and r[0]}),
        "case_suites": len({r[4] for r in presence if r[2] == "windows-case"}),
        "case_unresolved_symbols": len(
            {r[1] for r in presence if r[2] == "windows-case" and not r[0]}
        ),
        "native_rows": sum(r[2] == "native-integration" for r in presence),
        "native_api_names": len(
            {r[0] for r in presence if r[2] == "native-integration" and r[0]}
        ),
        "native_sources": len(
            {r[3] for r in presence if r[2] == "native-integration"}
        ),
    }
    rows, flat = [], []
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
            g["both"] += int(both)
            g["trace"] += int("same" in (modes[k]["32"] + modes[k]["64"]))
            g["golden"] += int("golden" in (modes[k]["32"] + modes[k]["64"]))
            g["any"] += int(status > 0)
            g["source"] += int(bool(src))
            g["call_only"] += int(status == 2)
            g["lookup_only"] += int(status == 1)
            g["partial_only"] += int(status == 3)
            g["no_hit"] += int(status == 0)
        api = api_id(k)
        test_sources = presence_sources.get(api, [])
        rows.append(
            [group, typ, name, dll, status, a, b, loc, count, bool(test_sources), len(test_sources), test_sources]
        )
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
    cols = "total windows both trace golden source any call_only lookup_only partial_only no_hit"
    csv_file(
        out,
        "coverage",
        "scope " + cols + " windows_pct any_pct",
        (
            (
                k,
                *(v[x] for x in cols.split()),
                round(100 * v["windows"] / v["total"], 5),
                round(100 * v["any"] / v["total"], 5),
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
        groups=groups,
        behavioral_depth=distribution,
        trace_quality=stats,
        inspected_arch_suites=len(checks),
        test_presence=presence_summary,
    )
    (out / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf8")
    page = (HERE / "view.html").read_text(encoding="utf8")
    payload = json.dumps(
        dict(
            rows=rows,
            tags=TAGS,
            details=details,
            version=VERSION,
            sha=sha,
            base=BASE + sha + "/",
        ),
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
        "",
        "### Test presence (not Windows results)",
        "",
        f"`api-tests.csv` lists {presence_summary['resolved_api_names']:,} catalog API names "
        f"with source-level test presence: {presence_summary['case_api_names']:,} names in "
        f"{presence_summary['case_suites']:,} reviewed case suites "
        f"({presence_summary['case_rows']:,} case-rule/API entries), and "
        f"{presence_summary['native_api_names']:,} names in "
        f"{presence_summary['native_sources']:,} native integration-test source files "
        f"({presence_summary['native_rows']:,} explicit API-call entries). "
        f"{presence_summary['case_unresolved_symbols']:,} additional case-rule symbols do "
        "not resolve in the pinned metadata catalog.",
        "This inventory means only that a reviewed case rule or registered native test source "
        "names the API. It is not a passing test result, a Windows observation, or evidence "
        "of correctness; it does not change the Windows result statuses or observation floor.",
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
    a = parser.parse_args()
    with tempfile.TemporaryDirectory() as d:
        sha = snapshot(ROOT, "HEAD", Path(d))
        generate(Path(d), sha, a.metadata, REPORT, a.base)
