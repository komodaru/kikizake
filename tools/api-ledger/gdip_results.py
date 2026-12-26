"""GDI+ x86 bitmap decoding and the status of each lock and unlock."""

import hashlib
import re


SOURCE = "8b9ec41d3b0106b46bdc7cdeda38ebb766a91bd29655a772ea9dc20c5448ad33"
OUTPUT = "0875257524a2fbf8dc1ff3747e42e6785323378f39be944bfe810e310414b8a6"


def bind(source, output):
    # Two calls in the same printf have a defined position in the output,
    # independent of the order in which the arguments were evaluated.
    if [n for n, _ in output] != list(range(1, 97)):
        raise ValueError("incomplete gdip recording")
    if hashlib.sha256("\n".join(text for _, text in output).encode()).hexdigest() != OUTPUT:
        raise ValueError("unreviewed gdip recording")
    lines = source.splitlines()
    rows = []

    def add(n, line, name):
        if not re.search(r"\b" + name + r"\(", lines[line - 1]):
            raise ValueError(f"missing {name} at line {line}")
        rows.append((name, line, n, output[n - 1][1]))

    add(1, 167, "GdiplusStartup")
    for n, text in output:
        if text.startswith("  load "):
            add(n, 103, "GdipCreateBitmapFromStream")
        elif re.match(r"  \d+x\d+ format ", text):
            for field in ("Width", "Height", "PixelFormat", "Type"):
                add(n, 112, "GdipGetImage" + field)
            add(n, 113, "GdipGetImageFlags")
            add(n, 114, "GdipGetImagePaletteSize")
            if " pflags " in text:
                add(n, 118, "GdipGetImagePalette")
        elif text.startswith("  pixels "):
            add(n, 127, "GdipBitmapGetPixel")
        elif text.startswith("  lock "):
            add(n, 136, "GdipBitmapLockBits")
            if " unlock " in text:
                add(n, 154, "GdipBitmapUnlockBits")

    for line in (220, 221):
        add(60, line, "GdipBitmapLockBits")
    for line in (222, 223):
        add(60, line, "GdipBitmapUnlockBits")
    add(61, 225, "GdipCreateHBITMAPFromBitmap")
    add(61, 227, "GetObjectA")
    add(62, 233, "GdipCloneImage")
    for n, line in ((81, 258), (87, 263), (92, 268), (95, 272)):
        add(n, line, "GdipCreateBitmapFromScan0")
    for n, line in ((84, 260), (88, 264)):
        add(n, line, "GdipBitmapSetPixel")
    add(96, 274, "GdipGetImageDecodersSize")
    return sorted(rows, key=lambda row: row[2])
