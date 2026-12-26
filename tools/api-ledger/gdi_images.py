"""x86 GDI composite drawings, without inferring unprinted return values."""

from hashlib import sha256


SOURCE = "bdc28277f54d4e9cfdbb557e51f324249e057f5041d05e802972a105b7995941"
_C = "c43ec2ca625e3aef056e629641ebce3ee7cb4959fdb612397e0c315ceb865c52"
_STDOUT = "efddc5dafb1c4a176bf7df9c2036a219af1c46d07cff69cfa59af1cb2b031b29"

# stdout line, shot() site, recorded tolerance, calls with distinct visible
# effects in that shot. The brush paints the bottom strip. The ellipse clips
# the fill together with the excluded stripe and the intersected rectangle.
SHOTS = {
    "brushes": (7, 141, 0, {"CreatePatternBrush": (131,)}),
    "clip": (15, 181, 0, {"SelectClipRgn": (168,)}),
    "patblt_pixels": (18, 208, 0, {"SetPixelV": (205,)}),
    "stretchdibits": (21, 242, 0, {
        "StretchDIBits": (227, 231, 236, 240),
        "SetDIBitsToDevice": (235,),
    }),
    "alphablend": (22, 260, 2, {"AlphaBlend": (254, 255, 256, 257)}),
    "gradientfill": (23, 270, 2, {"GradientFill": (265, 268)}),
    "transparentblt": (24, 274, 0, {"TransparentBlt": (272, 273)}),
}

_IMAGES = {
    "brushes": "19dab743472e2895d313aeb7136de0276e7d6acaefc80a5d28482757d238adf3",
    "clip": "79a337d5eb4019ab2edf2fd2dd22de95874263233053a94b6691255b2972339d",
    "patblt_pixels": "5c0bb344831efd2f6d10832bb2ddcb566a4655376b62955ff5314698f62dfae7",
    "stretchdibits": "09d98f2870aab792157d89bb37533e6de458c2a068b90e6dc0e70fda7dd3f664",
    "alphablend": "ce2ccebe9b6446d1814d5ee8aa829f68c8bdde7546f1c949cc06986807b49c03",
    "gradientfill": "f22820def12fad816c186c0938901fb93e4d23f942b4d7861a7f0e69c61393ee",
    "transparentblt": "f9e0792556a7fe31e0d686103d0109aca3abb217b87712e20cc893d547eaf152",
}


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed GDI source")
    if [n for n, _ in output] != list(range(1, 32)):
        raise ValueError("incomplete or reordered GDI recording")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed GDI output")
    lines = source.splitlines()
    rows = []
    for label, (ln, shot, tol, sites) in SHOTS.items():
        result = output[ln - 1][1]
        if result != f"image {label} 64 64 {tol}" or lines[shot - 1].strip() != f'shot("{label}", {tol});':
            raise ValueError(f"unexpected GDI recording for {label}")
        for name, calls in sites.items():
            for site in calls:
                if name + "(" not in lines[site - 1] or site >= shot:
                    raise ValueError(f"missing {name} at {site}")
                rows.append((name, site, ln, result))
    return rows


def image_path(root, result):
    parts = result.split()
    if len(parts) != 5 or parts[1] not in SHOTS:
        raise ValueError("unreviewed GDI image")
    label = parts[1]
    if result != f"image {label} 64 64 {SHOTS[label][2]}":
        raise ValueError("unexpected GDI image descriptor")
    relative = f"golden/probes/gdi-32/{label}.png"
    path = root / relative
    if not path.is_file() or sha256(path.read_bytes()).hexdigest() != _IMAGES[label]:
        raise ValueError(f"missing or changed GDI image for {label}")
    return relative
