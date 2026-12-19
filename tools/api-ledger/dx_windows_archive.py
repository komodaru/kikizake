"""Reviewed D3D12/DXGI Windows archives, separate from any coverage or parity count."""
import argparse
import csv
import hashlib
from pathlib import Path
import sys

from legacy_observed import blocks
from windows import source_digest

PINS = {
    "d3d12": (
        "ce4e2b06a87824ecfc2cb8a68a93c741543a3be66976030d7cf87701b4cc9697",
        "7851891761b02ef9c6850c663db0703ee554ab0ace70e396f8c65447c531aeb0",
        "1bb215dc32889bc9234f965d76f83666ada77290af76f8e08792b3aefd5ebd8b",
    ),
    "d3d12rm": (
        "fe03239405ece0d197228f27e59fb118d50ef78720ad0fed55c82b1c4eceeac9",
        "358c5457a08ef330ce58f321b9ec973b04ec14b46835b24a26868add6cb2885e",
        "358c5457a08ef330ce58f321b9ec973b04ec14b46835b24a26868add6cb2885e",
    ),
    "dxgi": (
        "7e131b867d56982bc202801a24492c54a1b803f4e28c9cfca75c42903755cefd",
        "85527469efe17245d028ff8f0bfe06ea0922189445fefb4ba706d67b76b4f1d1",
        "1d57959b415bf1f282599206e53a4ed931d31a6f122b5ac21b8b0ec70b84376a",
    ),
}
# SDK declaring interface, case, fixture, exact output line, source line and exact result.
BINDINGS = {
    "d3d12": (
        ("D3D12CreateDevice", "fp-format-0", "default_adapter_unidentified", 3, 83, "device12 ok"),
        ("ID3D12Device.GetCopyableFootprints", "fp-format-0", "invalid_descriptor_sentinel", 12, 136,
         "total ffffffffffffffff"),
    ),
    "d3d12rm": (
        ("ID3D12Device5.RemoveDevice", "clear-removed", "controlled_removal_default_adapter", 4, 603, "remove12 ok"),
    ),
    "dxgi": (
        ("CreateDXGIFactory2", "factory", "factory_creation", 3, 38, "factory ok"),
        ("IDXGIFactory4.EnumWarpAdapter", "factory", "software_warp_enumeration", 4, 47, "warp vendor 1414 device 8c flags 2"),
        ("IDXGIAdapter1.GetDesc1", "factory", "software_warp_description", 4, 50, "warp vendor 1414 device 8c flags 2"),
        ("IDXGIFactory5.CheckFeatureSupport", "tearing", "factory_query", 17, 150, "tearing 1"),
        ("IDXGIFactory1.EnumAdapters1", "adapters", "general_adapter_enumeration", 20, 176, "adapters 2 last 1414 8c 2"),
        ("IDXGIFactory2.CreateSwapChainForHwnd", "color-0", "default_adapter_unidentified", 24, 87,
         "swapchain = 40 40 57 0 1 0 20 2 0 4 0 0 index 0"),
        ("IDXGISwapChain1.GetDesc1", "color-0", "default_adapter_unidentified", 24, 68,
         "swapchain = 40 40 57 0 1 0 20 2 0 4 0 0 index 0"),
        ("IDXGISwapChain3.GetCurrentBackBufferIndex", "color-0", "default_adapter_unidentified", 24, 71,
         "swapchain = 40 40 57 0 1 0 20 2 0 4 0 0 index 0"),
        ("IDXGISwapChain3.CheckColorSpaceSupport", "color-0", "default_adapter_unidentified", 25, 162, "color 1 set 00000000"),
        ("IDXGISwapChain3.SetColorSpace1", "color-0", "default_adapter_unidentified", 25, 165, "color 1 set 00000000"),
    ),
}


def match(suite, arch, computed, recorded, status, cases, stdout):
    fingerprint, x86, x64 = PINS[suite]
    if (computed != fingerprint or recorded.strip() != fingerprint or status.strip() != "0"
            or hashlib.sha256(stdout).hexdigest() != {"32": x86, "64": x64}[arch]):
        return ()
    text = stdout.decode("utf-8")
    if text.splitlines()[0] != f"kikizake {suite}":
        return ()
    inputs = blocks(cases, inputs=True)
    output = blocks(text, inputs=False)
    if list(inputs) != list(output):
        return ()
    return tuple(binding for binding in BINDINGS[suite] if (binding[3], binding[5]) in output[binding[1]])


def collect(root):
    for suite in PINS:
        casefile = root / f"cases/{suite}.txt"
        computed = source_digest(root, suite)
        cases = casefile.read_text(encoding="utf-8")
        scope = "DXGI" if suite == "dxgi" else "D3D12"
        source = "dxgi.c" if suite == "dxgi" else "d3d12.c"
        for arch in ("32", "64"):
            rel = f"golden/{suite}-{arch}"
            folder = root / rel
            try:
                values = match(suite, arch, computed, (folder / "src").read_text(encoding="ascii"),
                               (folder / "exit").read_text(encoding="ascii"), cases,
                               (folder / "stdout.txt").read_bytes())
            except FileNotFoundError:
                continue
            for api, case, fixture, line, src, result in values:
                yield scope, arch, api, case, fixture, f"runner/{source}#L{src}", f"{rel}/stdout.txt#L{line}", result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = p.parse_args()
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(("scope", "arch_bits", "sdk_identity", "case", "fixture", "source", "archive", "result"))
    out.writerows(collect(args.root))


if __name__ == "__main__":
    main()
