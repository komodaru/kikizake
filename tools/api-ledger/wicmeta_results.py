"""Match the published x86 WIC metadata queries, including calls without a value."""

from hashlib import sha256
import re


SOURCE = "cb72476add966799cda6ac42c0c0317a9893da2c41b0b2206bb9dc879351f009"
_C_TEXT = "dcd099411d3650925767c118a08b9e349578a4bc9af004c02d6526850fd6ae7c"


def bind(source, output):
    source = source.replace("\r\n", "\n")
    if sha256(source.encode()).hexdigest() != _C_TEXT:
        raise ValueError("unreviewed WIC metadata source")
    lines = source.splitlines()
    rows = []

    def take(site, reply):
        number = len(rows) + 1
        if number > len(output) or output[number - 1] != (number, reply):
            raise ValueError(f"unexpected WIC metadata reply at {number}")
        match = re.search(r"\b(CoCreateInstance|IWIC\w+_\w+|IEnumString_Next)\(", lines[site - 1])
        if not match:
            raise ValueError(f"missing WIC metadata invocation at {site}")
        rows.append((match[1], site, number, reply))

    take(100, "WICImagingFactory 0")
    # reader() in main, in order. BMP has no reader and ends at the first reply.
    for label, kind in (("png_plain", "png"), ("png_meta", "png"), ("bmp24", None),
                        ("jpeg", "jpeg"), ("gif", "gif")):
        if not kind:
            take(59, "bmp24: GetMetadataQueryReader 0x88982f81 null")
            continue
        take(59, f"{label}: GetMetadataQueryReader 0 reader")
        take(63, f"  GetContainerFormat 0 {kind}")
        take(67, "  GetLocation size 0 2")
        take(69, '  GetLocation 0 2 "/"')
        if kind != "png":
            continue
        take(73, "  GetEnumerator 0")
        values = ()
        if label == "png_meta":
            for entry in ("/sRGB", "/gAMA", "/tEXt", "/[1]tEXt"):
                take(78, "    " + entry)
            values = ("17 1", "17 1", "19 45455", '30 "paint"')
        for i, call in enumerate(lines[83:91]):
            query = re.fullmatch(r'query\(r, L"([^"]+)"\);', call.strip())
            if not query:
                raise ValueError("invalid WIC query call")
            hr, value = ("0", values[i]) if i < len(values) else ("0x88982f40", "0")
            take(44, f"  {query[1]}: {hr} vt {value}")
            take(52, f"  {query[1]} (no value): {hr}")
    if len(output) != len(rows):
        raise ValueError("extra WIC metadata output")
    return rows
