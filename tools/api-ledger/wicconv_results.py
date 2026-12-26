"""Attribute printed fields in the published WIC x86 format conversion probe."""

from hashlib import sha256
import re


SOURCE = "cb8d6a3ce63dbdafbd5bac18f851c73799e4e0897fb4fd93ce3c44efc2f57191"
_C_TEXT = "6d59be39ddb7f5849c6133c921754aff6c10ae86381c98f81fdaf2f3c597dbb2"
_OUTPUT = "fe8c68cdf5f192cab0e56c1f080ac8e8fdd491192e90256b1ffb7f054b7ff85e"


def bind(source, output):
    source = source.replace("\r\n", "\n")
    if sha256(source.encode()).hexdigest() != _C_TEXT:
        raise ValueError("unreviewed WIC conversion source")
    # Repeated format pairs use different input seeds. Pin the byte dumps
    # and row order, including the boundaries between the two seed runs.
    if [n for n, _ in output] != list(range(1, 946)):
        raise ValueError("incomplete or unordered WIC conversion output")
    if sha256("".join(s + "\n" for _, s in output).encode()).hexdigest() != _OUTPUT:
        raise ValueError("unreviewed WIC conversion transcript")
    lines = source.splitlines()
    rows = []

    def take(number, pattern, *sites):
        reply = output[number - 1][1]
        if not re.fullmatch(pattern, reply):
            raise ValueError(f"wrong WIC conversion reply at {number}")
        for site in sites:
            calls = re.findall(r"\b(CoCreateInstance|IWIC\w+_\w+)\(", lines[site - 1])
            if site == 58 and calls == ["IWICBitmap_SetPalette", "IWICPalette_Release"]:
                calls.pop()  # Release follows printf and does not supply its return value.
            if len(calls) != 1:
                raise ValueError(f"ambiguous WIC conversion invocation at {site}")
            rows.append((calls[0], site, number, reply))

    take(1, "WICImagingFactory 0", 269)
    # The GUID fields are equality tests against the requested format.
    formats = re.findall(r'&GUID_WICPixelFormat\w+, "(\w+)", (\d+)', source)
    for n, (name, bits) in enumerate(formats, 2):
        take(n, rf"info {name} qi 0 type 32 guid 1 clsid 1 bits {bits} channels \d+ transparency [01] numeric \d+",
             241, 243, 249, 250, 251, 252, 253, 254)
    take(25, "info unknown 0x88982f50 out 0", 263)

    # Only the CanConvert flag and CopyPixels bytes are printed on this path.
    for n in range(26, 110):
        if n in (45, 47, 49, 51, 108):
            take(n, r"[1248]bppIndexed: SetPalette 0", 58)
        else:
            take(n, r"\w+>\w+: can [01] [0-9a-f]+", 70, 76)
    # GetColors supplies the count in the summary. Do not count the same
    # call again for the subsequent dump of palette entries.
    for i in range(22):
        take(110 + 2 * i, rf"palette {2 + i // 2} {i % 2}: type \d+ count \d+ bw [01] gray [01] alpha [01]",
             129, 125, 126, 127, 128)
    for n in range(154, 170):
        take(n, r"flip (?:0|0x[0-9a-f]+): 0 (?:3x2|2x3) 0(?: [0-5]){6}", 147, 149, 151)
    # Each row prints a slice of the scaler's CopyPixels output.
    for n in range(170, 938):
        take(n, r"w [0-3] \d+x\d+ (?:100|255) [xy][0-7](?: \d+)+", 183)
    take(938, "cmyk init 0", 209)
    for n, name in ((940, "gray16"), (942, "rgb48"), (944, "rgba64")):
        take(n, f"{name}_ramp init 0", 226)
    return rows
