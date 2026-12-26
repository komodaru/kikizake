"""Public x86 windowlife observations. Sites are one-based source lines."""

from hashlib import sha256


SOURCE = "000a26e26158d8eb67240725d1d71b6d2d89c1143d53a74539f4089d4922573c"
_C = "2d651998e3a16779169508fafb705789063459a21a7f89f450cd6787b7046046"
_STDOUT = "840410a0b8b805e1e6935878313cee9fef53c50199fc50557d41bc551cd9e2c8"

# Only live windows. No handle values, calls after destruction, or invalid
# parent changes. One row per site and printed line, including loop totals.
_SITES = (
    *(("RegisterClassA", 26, n) for n in (1, 3, 6, 9, 10, 11, 12)),
    *(("GetClassLongA", 31, n) for n in (2, 4, 7)),
    *(("GetWindowLongA", 35, n) for n in (5, 8)),
    ("GetParent", 69, 20),
    ("IsChild", 70, 21),
    ("GetAncestor", 71, 22),
    ("SetParent", 61, 23),
    ("GetParent", 73, 24),
    ("IsChild", 73, 24),
    ("SetParent", 61, 25),
    *(("CreateWindowExA", 151, n) for n in (33, 34, 35)),
    *(("IsWindowVisible", 154, n) for n in (33, 34, 35)),
    ("CreateWindowExA", 157, 36),
    ("SendMessageA", 158, 36),
    ("GetDC", 161, 37),
    ("GetPixel", 168, 38),
    ("PostMessageA", 183, 39),
    ("PostThreadMessageA", 191, 40),
    ("PeekMessageA", 195, 41),
    ("PostMessageA", 198, 41),
    ("IsMenu", 210, 42),
    ("IsMenu", 212, 43),
    ("LoadCursorA", 225, 45),
    ("LoadIconA", 226, 45),
    ("LoadImageA", 227, 45),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed windowlife source")
    if [n for n, _ in output] != list(range(1, 47)):
        raise ValueError("incomplete or reordered windowlife recording")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed windowlife output")
    lines = source.splitlines()
    rows = []
    for name, site, ln in _SITES:
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"missing {name} at {site}")
        rows.append((name, site, ln, output[ln - 1][1]))
    return sorted(rows, key=lambda row: row[2])
