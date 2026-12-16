"""Read archived Masu Winetest/rostests summaries, without running tests or scoring API coverage."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import sys

SCHEMA = 1
LIMIT = 2 * 1024 * 1024
SUITES = frozenset(("winetest", "rostests"))
ARCHES = frozenset(("i386", "x86_64"))
STATUS = frozenset(("ok", "fail", "crash", "timeout"))
KINDS = frozenset(("archived", "recorded", "synthetic"))
LINEAGES = frozenset(("unclassified", "wine", "wine-shared", "reactos-independent"))
BLOCKERS = frozenset(("unsupported_runtime_api", "fixture_dependency", "runner_error"))
KEY = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.+-]*:(?:[A-Za-z0-9_][A-Za-z0-9_.+-]*|--list)\Z")
MODULE = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.+-]*\Z")
HEADER = re.compile(
    r"# tests/winetest/run\.py (?:--suite (winetest|rostests) )?--arch (i386|x86_64)"
    r"( --native)?: <dll>:<test> status failures executed \(([^()]*) on (Windows|sake)\)\Z"
)


def object_with_keys(value, required, optional, label):
    if not isinstance(value, dict) or not required <= value.keys() <= required | optional:
        raise ValueError(f"{label}: invalid fields")
    return value


def atom(value, label, pattern=None):
    if not isinstance(value, str) or not value or len(value) > 180 or not value.isprintable():
        raise ValueError(f"{label}: invalid identifier")
    if pattern and re.fullmatch(pattern, value) is None:
        raise ValueError(f"{label}: invalid identifier")
    return value


def member(value, choices, label):
    atom(value, label)
    if value not in choices:
        raise ValueError(f"{label}: unsupported value")
    return value


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate manifest key: {key}")
        result[key] = value
    return result


def read(path):
    if not path.is_file():
        raise ValueError(f"{path.name}: not a regular file")
    with path.open("rb") as stream:
        data = stream.read(LIMIT + 1)
    if len(data) > LIMIT:
        raise ValueError(f"{path.name}: input exceeds {LIMIT} bytes")
    return data


def artifact(root, path, want_digest):
    relative = Path(atom(path, "artifact path"))
    if relative.is_absolute() or ".." in relative.parts:
        raise ValueError("artifact path must stay inside the manifest directory")
    path = (root / relative).resolve()
    if not path.is_relative_to(root):
        raise ValueError("artifact resolves outside the manifest directory")
    data = read(path)
    if hashlib.sha256(data).hexdigest() != want_digest:
        raise ValueError(f"{path.name}: artifact SHA-256 mismatch")
    return data.decode("utf-8")


def revision(value, label):
    meta = object_with_keys(value, {"repository", "revision"}, {"license", "archive_sha256"}, label)
    atom(meta["repository"], f"{label} repository", r"https://[^ \t]+")
    atom(meta["revision"], f"{label} revision", r"[0-9a-f]{40}")
    if "license" in meta:
        atom(meta["license"], f"{label} license")
    if "archive_sha256" in meta:
        atom(meta["archive_sha256"], f"{label} archive digest", r"[0-9a-f]{64}")
    return meta


def tsv(text, suite, arch, backend):
    lines = text.splitlines()
    head = HEADER.fullmatch(lines[0]) if lines else None
    if head is None or (head[1] or "winetest", head[2]) != (suite, arch):
        raise ValueError("artifact header does not identify the Masu suite and architecture")
    if bool(head[3]) != (backend == "native-windows") or head[5] != ("Windows" if head[3] else "sake"):
        raise ValueError("artifact header does not identify the declared backend")
    rows = {}
    for line in lines[1:]:
        if not line or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 4 or KEY.fullmatch(fields[0]) is None or fields[1] not in STATUS:
            raise ValueError("invalid Masu result row")
        key, status, failures, executed = fields
        if key in rows or any(re.fullmatch(r"[0-9]{1,9}", n) is None for n in (failures, executed)):
            raise ValueError(f"{key}: duplicate or invalid result row")
        f, e = int(failures), int(executed)
        if (status == "ok" and f) or (status == "fail" and not f):
            raise ValueError(f"{key}: status disagrees with failure count")
        rows[key] = {"status": status, "failures": f, "executed": e}
    if not rows:
        raise ValueError("empty Masu report")
    return rows


def annotations(values, rows):
    if not isinstance(values, dict):
        raise ValueError("test details must be keyed by test")
    for key, value in values.items():
        if key not in rows:
            raise ValueError(f"{key}: details without a result row")
        obj = object_with_keys(value, set(), {"todo", "skipped", "blocker", "lineage"}, "test details")
        for field in ("todo", "skipped"):
            n = obj.get(field)
            if n is not None and (type(n) is not int or not 0 <= n < 10**9):
                raise ValueError(f"{key}: invalid {field} count")
        if "blocker" in obj:
            blocker = object_with_keys(obj["blocker"], {"kind", "code"}, set(), "blocker")
            member(blocker["kind"], BLOCKERS, "blocker kind")
            atom(blocker["code"], "blocker code", r"[A-Za-z0-9_.!:+-]{1,96}")
        if "lineage" in obj:
            member(obj["lineage"], LINEAGES, "test lineage")
    for key, row in rows.items():
        details = values.get(key, {})
        for name in ("todo", "skipped", "blocker", "lineage"):
            row[name] = details.get(name, "unclassified" if name == "lineage" else None)


def result(root, value, suite, arch, backend):
    required = {"backend", "kind", "path", "sha256"}
    optional = {"os_build", "toolchain", "binary_sha256", "details"}
    obj = object_with_keys(value, required, optional, f"{backend} artifact")
    if obj["backend"] != backend:
        raise ValueError("result backend does not match its role")
    member(obj["kind"], KINDS, "recording kind")
    for key in ("os_build", "toolchain", "binary_sha256"):
        if obj.get(key) is not None:
            atom(obj[key], key, r"[0-9a-f]{64}" if key == "binary_sha256" else None)
    sha = atom(obj["sha256"], "artifact SHA-256", r"[0-9a-f]{64}")
    rows = tsv(artifact(root, obj["path"], sha), suite, arch, backend)
    annotations(obj.get("details", {}), rows)
    # Do not expose local paths in the report. Legacy files do not identify the
    # toolchain, native OS build, or executable bytes uniformly; keep nulls.
    meta = {key: obj.get(key) for key in ("backend", "kind", "sha256", "os_build", "toolchain", "binary_sha256")}
    return meta, rows


def summarize(key, native, target):
    if key.endswith(":--list"):
        return "runner_error"
    for side in (target, native):
        if side and side["blocker"]:
            return side["blocker"]["kind"]
    for side in (target, native):
        if side and side["status"] in ("crash", "timeout"):
            return "run_incomplete"
    if native is None:
        return "no_native_result"
    if native["status"] != "ok":
        return "native_not_clean"
    if target is None:
        return "target_result_missing"
    empty = [side for side in (native, target) if side["executed"] == 0]
    if empty:
        return "skip_only" if all(side["skipped"] for side in empty) else "no_checks_observed"
    fields = ("status", "failures", "executed")
    return "aggregate_agreement" if all(native[k] == target[k] for k in fields) else "aggregate_delta"


def report(manifest, module):
    raw = read(manifest)
    obj = object_with_keys(json.loads(raw.decode("utf-8"), object_pairs_hook=unique),
                           {"schema", "suite", "arch", "upstream", "runner", "native", "target"}, set(), "manifest")
    if type(obj["schema"]) is not int or obj["schema"] != SCHEMA:
        raise ValueError("unsupported external manifest schema")
    suite = member(obj["suite"], SUITES, "external suite")
    arch = member(obj["arch"], ARCHES, "architecture")
    upstream = revision(obj["upstream"], "upstream")
    if "license" not in upstream:
        raise ValueError("upstream license notice is required")
    runner = revision(obj["runner"], "runner")
    if module:
        atom(module, "module", MODULE.pattern)
    root = manifest.resolve().parent
    nmeta, native = (None, {}) if obj["native"] is None else result(root, obj["native"], suite, arch, "native-windows")
    tmeta, target = (None, {}) if obj["target"] is None else result(root, obj["target"], suite, arch, "masu-sake")
    if nmeta and tmeta and (nmeta["kind"] == "synthetic") != (tmeta["kind"] == "synthetic"):
        raise ValueError("synthetic results cannot be paired with recorded or archived results")
    ids = sorted(native.keys() | target.keys())
    selected = [key for key in ids if not module or key.split(":", 1)[0] == module]
    if not selected:
        raise ValueError("no cases selected")
    rows = []
    for key in selected:
        n, t = native.get(key), target.get(key)
        rows.append({"test": key, "status": summarize(key, n, t), "native": n, "target": t})
    return {
        "schema": SCHEMA, "suite": suite, "arch": arch, "module": module or None,
        "manifest_sha256": hashlib.sha256(raw).hexdigest(), "upstream": upstream, "runner": runner,
        "inputs": {"native": nmeta, "target": tmeta},
        "inventory": {"modules": sorted({key.split(":")[0] for key in ids}),
                      "native_rows": len(native), "target_rows": len(target)},
        "selected_rows": len(rows), "counts": dict(Counter(row["status"] for row in rows)),
        "assertion_divergence": "not_evaluated_aggregate_only", "contributes_windows_api_coverage": False,
        "cases": rows,
    }


def main(argv):
    parser = argparse.ArgumentParser(prog="build.py external", description=__doc__)
    parser.add_argument("manifest", type=Path, help="pinned external report bundle manifest")
    parser.add_argument("--module", help="restrict to a whole module (default: all modules in the bundle)")
    args = parser.parse_args(argv)
    try:
        result = report(args.manifest, args.module)
    except (OSError, ValueError) as error:
        print(f"external report: {error}", file=sys.stderr)
        return 2
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0
