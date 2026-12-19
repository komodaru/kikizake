"""Separate pinned legacy-header and desktop GL/WGL declaration catalogs."""

import argparse
import csv
import hashlib
import json
import re
import subprocess
import xml.etree.ElementTree as ET
from pathlib import Path
from urllib.request import urlopen

import legacy_observed
from presence import declarations

ROOT = Path(__file__).resolve().parents[2]
MS = "microsoft/win32metadata/f1ccbb0019072335b0142cc6d140127d203d034a/generation/WinSDK/RecompiledIdlHeaders/um/"
GL = "KhronosGroup/OpenGL-Registry/6af574a14089ccfee87efe230ebcdd8742859813/xml/"
PINS = {
    "ddraw.h": (MS, "faa9634fb2f65d633dd4dea3a1be2bf28d117f43919c6089479237381b4907f5"),
    "d3d.h": (MS, "0912630face1250f3afbbb340c5ff1cda16d23d9a00432ae3358e8595d67809a"),
    "gl.xml": (GL, "b9ca2cfa5c676e901c20d34af3407f1687cde0f1336a5ff7a8974d04c7494ad3"),
    "wgl.xml": (GL, "9172b2f34cff8eb19ee5c1651b040019c0290a7075679df3a6da2a5f6ffd1f73"),
}
WGL_SHARED = {
    "ChoosePixelFormat", "DescribePixelFormat", "GetEnhMetaFilePixelFormat",
    "GetPixelFormat", "SetPixelFormat", "SwapBuffers",
    "wglUseFontBitmaps", "wglUseFontOutlines",
}
BASE = ("QueryInterface", "AddRef", "Release")
INTERFACE = r"^\s*DECLARE_INTERFACE_\(\s*(\w+)\s*,\s*(\w+)\s*\)"
METHOD = r"\bSTDMETHOD(?:_\s*\(\s*[^,]+,\s*|\s*\(\s*)(\w+)"
GROUPS = {
    "directdraw": "ddraw.h",
    "direct3d-1-7": "d3d.h",
    "desktop-gl-1.1": "gl.xml",
    "wgl-core": "wgl.xml",
}
# A reviewed opcode tests the named API. This deliberately omits inferred setup calls.
MAPPINGS = {
    "ddraw": ("bb99a6313e649acc0f52c705f2775e254e25a36da2cda83e04ce159ee157f50c", [
        ("ddblt", "", "directdraw:IDirectDrawSurface7.Blt"),
        ("ddfast", "", "directdraw:IDirectDrawSurface7.BltFast"),
        ("ddcolor", "", "directdraw:IDirectDrawSurface7.Blt"),
    ]),
    "opengl": ("ea397c72a239dfc2f819a3996ecca6bbc249e45fd6f371d21450b38ea503544f", [
        ("glerr", "", "desktop-gl-1.1:glGetError"),
        ("glcur", "", "wgl-core:wglGetCurrentContext wgl-core:wglGetCurrentDC"),
        ("glrelease", "", "wgl-core:wglMakeCurrent wgl-core:wglDeleteContext"),
    ]),
    "d3d7": ("6c1809b97adc9916badb81db0d0c1aad5c1ee34b84a12a5733d16da2b34f22fb", []),
}
# d3ddev dispatches by the current d3d selector, never by the suite name.
DEVICES = {"2": "IDirect3D2", "3": "IDirect3D3", "7": "IDirect3D7"}


def header_names(text):
    clean = re.sub(r"/\*[\s\S]*?\*/|//[^\n]*", "", text)
    starts = re.findall(INTERFACE, clean, re.M)
    blocks = re.findall(INTERFACE + r"\s*\{([^}]+)\}", clean, re.M)
    known = {"IUnknown": BASE}
    rows = set()
    if not starts or len(starts) != len(blocks):
        raise ValueError("unrecognised interface declarations")
    for iface, parent, body in blocks:
        methods = tuple(re.findall(METHOD, body))
        inherited = known.get(parent)
        if iface in known or not inherited or methods[:len(inherited)] != inherited:
            raise ValueError(f"ambiguous interface layout: {iface} / {parent}")
        own = methods[len(inherited):]
        if not own or len(set(methods)) != len(methods) or body.count("STDMETHOD") != len(methods):
            raise ValueError(f"unrecognised methods in {iface}")
        known[iface] = methods
        rows.update((iface, method) for method in own)
    rows.update(("", name) for name in re.findall(r"^\s*extern\b[^;{}]*?\bWINAPI\s+(DirectDraw\w+)\s*\(", clean, re.M))
    return rows


def xml_names(data, api, version):
    root = ET.fromstring(data)
    names = set()
    seen = False
    for f in root.findall("feature"):
        if f.get("api") != api or tuple(map(int, f.attrib["number"].split("."))) > version:
            continue
        seen = True
        for elem in f:
            if elem.get("profile") not in (None, "compatibility") or elem.get("api") not in (None, api):
                continue
            keys = {c.attrib["name"] for c in elem.findall("command")}
            if elem.tag == "require":
                names |= keys
            elif elem.tag == "remove":
                names -= keys
    if not seen or not names:
        raise ValueError(f"empty {api} feature inventory")
    return {("", n) for n in names if api != "wgl" or n not in WGL_SHARED}


def read_pin(name, local):
    prefix, digest = PINS[name]
    if local:
        data = (local / name).read_bytes()
    else:
        with urlopen("https://raw.githubusercontent.com/" + prefix + name, timeout=30) as f:
            data = f.read(8 * 1024 * 1024)
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"SHA-256 mismatch for {name}")
    return data


def checked_declarations(suite, text, bindings):
    if suite != "d3d7":
        yield from declarations(text, bindings, {})
        return
    case, context, pending = None, None, []
    for line, raw in enumerate(text.splitlines(), 1):
        fields = raw.split()
        if not fields or fields[0].startswith("#"):
            continue
        op = fields[0]
        if op == "case":
            case, context, pending = fields[1], None, []
        elif op == "end":
            yield from pending
            case, context, pending = None, None, []
        elif op == "done":
            case, context, pending = None, None, []
        elif case is not None and op == "d3d":
            context = DEVICES.get(fields[1]) if len(fields) == 2 else None
        elif case is not None and context is not None and op == "d3ddev":
            pending.append((f"direct3d-1-7:{context}.CreateDevice", case, line))


def generate(data, git_show, out, sha, sources):
    domains = {
        "directdraw": header_names(data["ddraw.h"].decode("utf8")),
        "direct3d-1-7": header_names(data["d3d.h"].decode("utf8")),
        "desktop-gl-1.1": xml_names(data["gl.xml"], "gl", (1, 1)),
        "wgl-core": xml_names(data["wgl.xml"], "wgl", (1, 0)),
    }
    present = {}
    evidence, archive_status = {}, []
    inventory = {
        domain + ":" + ".".join(filter(None, (iface, name))): (domain, iface, name)
        for domain, names in domains.items() for iface, name in names
    }
    for suite, (digest, bindings) in sorted(MAPPINGS.items()):
        runner = f"runner/{suite}.c"
        if hashlib.sha256(git_show(runner)).hexdigest() != digest:
            raise ValueError(f"review legacy bindings for changed {runner}")
        path = f"cases/{suite}.txt"
        raw = git_show(path)
        declared = list(checked_declarations(suite, raw.decode("utf8"), bindings))
        measured, status = legacy_observed.collect(suite, path, raw, declared, git_show, sources)
        evidence.update(measured)
        archive_status.extend(status)
        for key, case, line in declared:
            if key not in inventory:
                raise ValueError(f"legacy binding outside the inventory: {key}")
            present.setdefault(key, (case, f"{path}#L{line}"))
    out.mkdir(parents=True, exist_ok=True)
    with (out / "legacy-test-presence.csv").open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow("id scope interface name status sample_case case_source observed_x86 observed_x64 source_sha256".split())
        for key, (domain, iface, name) in sorted(inventory.items()):
            sample = ["'" + s if s.startswith(("=", "+", "-", "@")) else s for s in present.get(key, ("", ""))]
            arches = ["yes" if (key, arch) in evidence else "" for arch in ("32", "64")]
            writer.writerow([key, domain, iface, name, "declared" if key in present else "no mapped declaration", *sample, *arches, PINS[GROUPS[domain]][1]])
    with (out / "legacy-windows-evidence.csv").open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow("id arch case golden result".split())
        for (key, arch), row in sorted(evidence.items()):
            writer.writerow([key, arch, *row])
    with (out / "legacy-windows-inputs.csv").open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow("suite arch status source_sha256_or_reason".split())
        writer.writerows(archive_status)
    dashboard = [
        [key, inventory[key][0], *present.get(key, ("", "")),
         [arch for arch in ("32", "64") if (key, arch) in evidence]]
        for key in sorted(inventory)
    ]
    (out / "legacy-view.json").write_text(json.dumps({"commit": sha, "rows": dashboard}), encoding="utf8")
    lines = [
        "## Legacy API test presence (declared cases)", "",
        "| Scope | Windows observed | Declared test | Inventory |", "|---|---:|---:|---:|",
    ]
    counts = {}
    for domain, rows in domains.items():
        n = sum(inventory[k][0] == domain for k in present)
        counts[domain] = (n, len(rows))
        observed = len({k for k, arch in evidence if inventory[k][0] == domain})
        measured = str(observed) if observed else "unknown"
        lines.append(f"| {domain} | {measured} | {n} | {len(rows)} |")
    lines += [
        "", "Scopes are separate views; some names overlap WinMD. No combined coverage is computed.",
        "Windows observed requires a completed, matching-source archived Windows case and an attributable result.",
        "Missing declarations or unverified/non-attributable archives are unknown, not evidence of absence.",
        "An observed error also counts. No model agreement, pass rate, or support for every Windows host is inferred.",
        "D3D 8/9, newer desktop GL, driver extensions and WinRT are outside these supplemental views.",
        "See legacy-test-presence.csv for pins and cases, legacy-windows-evidence.csv for samples, and legacy-windows-inputs.csv for verification status.",
    ]
    (out / "legacy-summary.md").write_text("\n".join(lines) + "\n", encoding="utf8")
    return counts


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--source-dir", type=Path, help="read the same four pinned files offline")
    args = parser.parse_args()
    data = {name: read_pin(name, args.source_dir) for name in PINS}
    sha = subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "--verify", "HEAD^{commit}"], text=True).strip()

    def git_show(path):
        return subprocess.check_output(["git", "-C", str(ROOT), "show", sha + ":" + path], stderr=subprocess.DEVNULL)

    paths = subprocess.check_output(
        ["git", "-C", str(ROOT), "ls-tree", "-rz", "--name-only", sha, "--", "runner"], text=True
    ).split("\0")
    sources = {
        p: git_show(p) for p in paths if p.count("/") == 1 and (p.endswith((".c", ".h")) or p == "runner/build.sh")
    }
    if not sources:
        raise ValueError("empty capture source inventory")
    generate(data, git_show, ROOT / "target" / "api-ledger", sha, sources)
