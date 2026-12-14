"""Positive evidence comes exclusively from the pinned Windows artifacts."""

import hashlib
import re
from collections import Counter

# Reviewed bindings between case instructions and distinctive Windows result lines.
# A helper may produce multiple results. No call is inferred just from a suite name.
RULES = {
    "d2d": [
        ("d2rot", r"rot", "D2D1MakeRotateMatrix"),
        ("d2skew", r"skew", "D2D1MakeSkewMatrix"),
        ("d2inv", r"inv", "D2D1IsMatrixInvertible D2D1InvertMatrix"),
        ("d2sincos", r"sincos", "D2D1SinCos"),
        ("d2tan", r"tan", "D2D1Tan"),
        ("d2vec3", r"vec3", "D2D1Vec3Length"),
        ("d2cs", r"cs", "D2D1ConvertColorSpace"),
        (
            "d2stroke",
            r"stroke =",
            "ID2D1Factory_CreateStrokeStyle "
            + " ".join(
                "ID2D1StrokeStyle_Get" + method
                for method in "StartCap EndCap DashCap LineJoin MiterLimit DashStyle DashOffset DashesCount".split()
            ),
        ),
    ],
    "ntstr": [
        (op, op, api)
        for op, api in zip(
            "a2i u2i i2a i2u a2u".split(),
            "RtlCharToInteger RtlUnicodeStringToInteger RtlIntegerToChar RtlIntegerToUnicodeString RtlAnsiStringToUnicodeString".split(),
        )
    ],
    "ntcase": [
        ("tab up", "tab up", "RtlUpcaseUnicodeChar"),
        ("tab down", "tab down", "RtlDowncaseUnicodeChar"),
    ],
    "opengl": [
        ("glpf", r"glpf \d+ n", "DescribePixelFormat"),
        ("glchoose", "glchoose", "ChoosePixelFormat"),
        ("glctx", "glctx ok", "GetPixelFormat"),
        ("glerr", "glerr", "glGetError"),
    ],
    "d3d9": [
        ("device", "device ok", "IDirect3D9_CreateDevice"),
        ("rs get", r"rs -?\d+ =", "IDirect3DDevice9_GetRenderState"),
        ("tss get", r"tss -?\d+ -?\d+ =", "IDirect3DDevice9_GetTextureStageState"),
        ("ss get", r"ss -?\d+ -?\d+ =", "IDirect3DDevice9_GetSamplerState"),
    ],
    "dwrite": [("dwfont", "dwfont analyze hr", "IDWriteFontFile_Analyze")],
    "wic": [
        (
            "convert",
            r"conv \d+ \d+ can",
            "IWICFormatConverter_CanConvert IWICFormatConverter_Initialize IWICFormatConverter_CopyPixels",
        )
    ],
}


def architectures(text):
    for bits, skip in [("32", "# x64 only"), ("64", "# x86 only")]:
        if not any(line.startswith(skip) for line in text.splitlines()):
            yield bits


def fnv(data):
    n = 0xCBF29CE484222325
    for b in data:
        n = ((n ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{n:016x}"


def source_digest(root, suite):
    h = hashlib.sha256()
    files = sorted(f for f in (root / "runner").iterdir() if f.suffix in (".c", ".h") or f.name == "build.sh")
    for f in [root / "cases" / (suite + ".txt"), *files]:
        h.update(f.name.encode() + b"\0" + f.read_bytes())
    return h.hexdigest()


def cases(text):
    groups = {}
    group = None
    for line, value in enumerate(text.splitlines(), 1):
        if value.startswith("case "):
            key = value.split()[1]
            if key in groups:
                raise ValueError(f"duplicate case {key}")
            group = groups[key] = (line, [])
        elif group is not None and value and not value.startswith("#") and value not in ("done", "end"):
            group[1].append((line, value))
    return groups


def check_header(header, name, digest, case_hash, recorder):
    fields = header.split()
    if len(fields) != 15 or fields[:3] != ["kikizake", "calls", name]:
        raise ValueError(f"wrong trace header {name}")
    items = dict(zip(fields[3::2], fields[4::2]))
    if (
        items.get("src") != digest
        or items.get("cases") != case_hash
        or items.get("shirusu") != recorder
        or items.get("other") != "0"
        or items.get("stdout") not in ("same", "repeated", "truncated", "differ")
        or int(items["events"]) <= 0
    ):
        raise ValueError(f"stale or invalid Windows trace {name}")


def trace_rows(lines):
    quality = "same"
    events = []
    for line, value in lines:
        if value.startswith("out "):
            if value not in ("out truncated", "out repeated", "out differ") or quality != "same":
                raise ValueError(f"invalid or conflicting Windows output marker at line {line}")
            quality = value.split()[1]
        elif value.startswith("bad "):
            return []
        else:
            m = re.fullmatch(r"(\w+)\(.*\) = (.+)", value)
            if not m:
                raise ValueError(f"unknown trace line {line}: {value[:80]}")
            if not m[2].startswith(("?", "<")):
                events.append((m[1], line, value))
    return [(name, line, value, quality) for name, line, value in events]


def bound(lines, output, rules):
    for prefix, label, symbols in rules:
        command = next((i for i, v in lines if v == prefix or v.startswith(prefix + " ")), None)
        if not command:
            continue
        result = next(
            (
                (i, v)
                for i, v in output
                if (
                    v == "device ok"
                    if label == "device ok"
                    else re.match(label + r" -?[0-9a-fA-F]+(?: |$)", v)
                )
            ),
            None,
        )
        if result:
            for symbol in symbols.split():
                yield symbol, command, *result


def collect(root, catalog):
    recorded = [
        s
        for s in (root / "spec/calls-suites.txt").read_text(encoding="utf8").splitlines()
        if s and not s.startswith("#")
    ]
    recorder = (root / "shirusu.rev").read_text().strip()
    evidence = {}
    stats = Counter()
    checks = []

    def add(symbol, mode, sample, result, source_line=""):
        keys = catalog.resolve(symbol)
        if len(keys) != 1:
            catalog.extra.setdefault(symbol, ("unmapped", sample))
            key = ("", "", symbol)
        else:
            key = next(iter(keys))
            if mode == "golden" and key not in catalog.source:
                raise ValueError(f"unbound source {symbol}")
        identity = key, arch, mode
        if identity not in evidence:
            evidence[identity] = [
                0,
                suite,
                case,
                source_line or f"{casepath}#L{inputs[case][0]}",
                sample,
                f"{goldpath}/stdout.txt#L{gold[case][0]}",
                result[:180],
                set(),
            ]
        evidence[identity][0] += 1
        evidence[identity][7].add((suite, case))

    for suite in sorted(set(recorded) | set(RULES)):
        digest = source_digest(root, suite)
        casepath = f"cases/{suite}.txt"
        data = (root / casepath).read_bytes()
        inputs = cases(data.decode("utf8"))
        case_hash = fnv(data)
        for arch in architectures(data.decode("utf8")):
            name = suite + "-" + arch
            goldpath = f"golden/{name}"
            directory = root / goldpath
            stdout = (directory / "stdout.txt").read_bytes()
            if (
                (directory / "src").read_text().strip() != digest
                or (directory / "exit").read_text().strip() != "0"
                or not stdout.startswith(("kikizake " + suite + "\r").encode())
                and not stdout.startswith(("kikizake " + suite + "\n").encode())
                or not stdout.rstrip().endswith(b"\ndone")
            ):
                raise ValueError(f"missing, stale or incomplete Windows golden {name}")
            gold = cases(stdout.decode("utf8"))
            if list(gold) != list(inputs):
                raise ValueError(f"Windows case order mismatch {name}")
            trace = {}
            tracehash = ""
            if suite in recorded:
                path = f"calls/{name}.txt"
                raw = (root / path).read_bytes()
                tracehash = hashlib.sha256(raw).hexdigest()
                text = raw.decode("utf8")
                check_header(text.splitlines()[0], name, digest, case_hash, recorder)
                trace = cases(text)
                if list(trace) != list(inputs):
                    raise ValueError(f"case order mismatch {name}")
            checks.append((name, len(gold), digest, hashlib.sha256(stdout).hexdigest(), tracehash))
            for case, (line, output) in gold.items():
                if any(s.startswith("bad line ") for _, s in output):
                    stats["bad"] += 1
                    continue
                if trace:
                    for api, ln, result, quality in trace_rows(trace[case][1]):
                        stats[quality] += 1
                        add(api, quality, f"{path}#L{ln}", result)
                for api, cmd, ln, result in bound(inputs[case][1], output, RULES.get(suite, [])):
                    add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
    return evidence, checks, stats
