"""Explicit DXGI surface and video allocator answers from the x86 MF probe."""

from hashlib import sha256
import re


SOURCE = "c82c1f14bcbfbd30deed6b635f9d7e577d139fc592ac58cfab8bb44d504de500"
_C = "6427a922f0f81536319ac4c04ff0bc7008d96e8bb96dca4236da4c6391d8ef2c"

# Driver selection is not printed. The same hr can come from WARP or a
# hardware retry at device creation. Neither branch gets credit here.
_REPLIES = (
    (1, "texture: 0", 56),
    (3, "subresource 1 of 1: 0", 61),
    (4, "buffer: 0", 62),
    # len was initialized to zero, so only max proves a getter wrote it.
    (5, "  max 128, current 0", 66),
    (6, "  IMFDXGIBuffer 0, IMF2DBuffer 0", 71),
    (7, "  resource 0, the texture 1", 75),
    (8, "  subresource 0 0", 78),
    (10, "  set: 0", 82),
    (12, "  get: 0, the texture 1", 84),
    (13, "  set NULL: 0", 87),
    (15, "  lock 0, max 128, current 128", 92),
    (17, "  unlock 0", 100),
    (21, "  lock2d 0, pitch 32, row 1 texel 0 0xff382818", 110),
    (22, "  contiguous 0, length 128", 113, 114),
    (23, "bottom-up lock2d 0, pitch 32, scanline 0 texel 0 0xff000000", 128),
    (24, "NV12 support: 0 2d 1 sample 1 lockable 1", 158),
    (26, "  texture: 0", 165),
    (27, "  view as 61: 0", 173),
    (28, "  view as 49: 0", 173),
    (31, "  staging copy: pitch>=8 1, the bytes 1", 186),
    (32, "NV12 render target 1", 206),
    (33, "  texture: 0", 211),
    (34, "  render target view as 61: 0", 218),
    (35, "  render target view as 49: 0", 218),
    (61, "  reset: 0", 363),
    (62, "  reader: 0", 370),
    (63, "  set NV12: 0", 378),
    (65, "  decoder: 0", 383),
    (66, "  d3d11 aware: 1", 389),
    (67, "  output 64x48 NV12 1", 397, 398),
    (68, "allocator: 0", 408),
    (70, "  manager: 0", 413),
    (71, "  init: 0", 422),
    (72, "  sample: 0", 425),
    (73, "  texture 64x48 format 87 bind 0x28 usage 0, the video device 1", 435, 437),
    (86, "  set ARGB32: 0", 480),
)

# reader() is called five times. Output 63 and 86 use different call sites
# for the same NV12 and ARGB32 labels; keep each occurrence separate.
_READERS = ((42, "RGB32"), (48, "NV12"), (53, "ARGB32"), (74, "ARGB32 of H.264"), (80, "NV12 of H.264"))


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mfdxgi source")
    if [ln for ln, _ in output] != list(range(1, 88)):
        raise ValueError("incomplete or reordered mfdxgi transcript")
    lines = source.splitlines()
    rows = []

    def reply(number, expected, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected mfdxgi result at {ln}")
        for site in sites:
            # Line 71 has two QueryInterface calls and one combined reply.
            names = set(re.findall(r"\b((?:I?MF|ID3D11)\w+)\(", lines[site - 1]))
            if len(names) != 1:
                raise ValueError(f"ambiguous mfdxgi site {site}")
            rows.append((names.pop(), site, ln, text))

    for args in _REPLIES:
        reply(*args)
    for first, name in _READERS:
        reply(first, "manager: 0", 258)
        reply(first + 1, "  reset: 0", 261)
        reply(first + 2, "reader with the device: 0", 267)
        reply(first + 3, f"  set {name}: 0", 277)
    return sorted(rows, key=lambda row: row[2])
