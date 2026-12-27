"""Selected Win32 results in the reviewed gdipfont x86 run."""

import hashlib
import re


SOURCE = "87f05edff80a12b2e71a43f5c47611e027f4c15ee9820f5cf5501ea969e59f87"
_C_TEXT = "bfddaf53664e79cd6db357289c5fbe321b4e57400c528637100f8b9543c0c0bf"
_OUTPUT = "2d85c1aa3e29a50143e34911492cf42e396538d472a216b5d309480c99f07306"

# status, call site, printed result. The generic family array is invoked at 191.
_GENERIC = (
    "GdipGetGenericFontFamilySansSerif",
    "GdipGetGenericFontFamilySerif",
    "GdipGetGenericFontFamilyMonospace",
)
_STATUS = (
    ("GdipNewPrivateFontCollection", 180, 5),
    ("GdipPrivateAddMemoryFont", 183, 6),
    ("GdipCreateFontFamilyFromName", 116, 7),
    *((name, 191, 10 + i) for i, name in enumerate(_GENERIC)),
    ("GdipGetFamilyName", 192, 10),
    # Only the first printf field (zero requested), never the NULL list.
    ("GdipGetFontCollectionFamilyList", 203, 14),
    ("GdipCreateFont", 226, 21),
    ("AddFontResourceExW", 278, 32),
    ("GdipCreateFontFromLogfontW", 301, 33),
    ("EnumFontFamiliesExW", 327, 37),
    ("GetOutlineTextMetricsW", 334, 38),
    ("GetOutlineTextMetricsA", 152, 49),
    ("GdipDeletePrivateFontCollection", 351, 52),
)

def bind(source, output):
    if hashlib.sha256(source.encode()).hexdigest() != _C_TEXT:
        raise ValueError("unreviewed gdipfont source")
    if [n for n, _ in output] != list(range(1, 53)):
        raise ValueError("incomplete gdipfont recording")
    if any("\n" in text or "\r" in text for _, text in output):
        raise ValueError("invalid gdipfont line boundary")
    if hashlib.sha256("\n".join(text for _, text in output).encode()).hexdigest() != _OUTPUT:
        raise ValueError("unreviewed gdipfont recording")
    lines = source.splitlines()
    rows = []
    for name, line, n in _STATUS:
        call = lines[line - 1]
        if name in _GENERIC:
            if lines[187].split(" = ")[1] != "{" + ", ".join(_GENERIC) + "};" or (
                call.strip() != "int s = gen[i](&f);" or n != 10 + _GENERIC.index(name)
            ):
                raise ValueError("wrong gdipfont dispatch")
        elif not re.search(r"\b" + name + r"\(", call):
            raise ValueError(f"missing {name} call at {line}")
        rows.append((name, line, n, output[n - 1][1]))
    return rows
