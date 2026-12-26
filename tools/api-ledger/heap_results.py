"""Bind selected successful x86 heap observations to the published call sites."""

import hashlib
import re


# The probe receipt and the C file have different digests.
SOURCE = "e827c20873f37be85d2c3fcef0f1c093f005dcfdfa5fd3e2eb6e9faa58e6550d"
C_SHA256 = "6b3de6ee98e142a7b994a8faeec48eec34b089a64d6436fcfebf229aed7c415b"

# E sets last error to 0xdead before evaluating its argument. A successful
# final GlobalUnlock returns zero and clears last error (the next one fails).
# Columns: source line, stdout line, printed expression value, last error.
EXPRESSIONS = (
    (27, 41, 1, 57005),
    (35, 45, 1, 57005),
    (39, 46, 100, 57005),
    (40, 47, 0, 57005),
    (42, 48, 1, 57005),
    (44, 50, 1, 57005),
    (45, 51, 0, 0),
    (48, 53, 5000, 57005),
    (49, 54, 1, 57005),
    (51, 55, 1, 57005),
    (52, 56, 33, 57005),
    (53, 57, 0, 57005),
    (54, 58, 1, 57005),
    (56, 59, 10, 57005),
    (57, 60, 0, 57005),
    (58, 61, 1, 57005),
    (59, 62, 1, 57005),
    (60, 63, 1, 57005),
    (68, 65, 1, 57005),
    (75, 68, 1, 57005),
    # IsBad*Ptr reports a predicate. Both true and false are observations.
    (77, 70, 0, 57005),
    (78, 71, 1, 57005),
    (79, 72, 1, 57005),
    (80, 73, 1, 57005),
    (81, 74, 1, 57005),
    (83, 76, 1, 57005),
    (101, 83, 1, 57005),
    (104, 86, 16640, 57005),
    (106, 88, 1, 57005),
    (108, 90, 1, 57005),
    (112, 93, 24576, 57005),
    (113, 94, 16384, 57005),
    (114, 95, 1, 57005),
    (116, 96, 3840, 57005),
    (118, 98, 1, 57005),
    (120, 99, 1, 57005),
    (122, 101, 1, 57005),
    (123, 102, 1, 57005),
    (124, 103, 1, 57005),
)


def bind(source, output):
    """Check the fixed loop order and the exact rows used as evidence."""
    source = source.replace("\r\n", "\n")
    if hashlib.sha256(source.encode()).hexdigest() != C_SHA256:
        raise ValueError("unreviewed heap.c source")
    if [n for n, _ in output] != list(range(1, 105)):
        raise ValueError("incomplete or reordered heap-32 output")
    lines = source.splitlines()
    rows = []

    def reply(number, expected, *sites):
        ln, actual = output[number - 1]
        if actual != expected:
            raise ValueError(f"unexpected heap-32 reply at line {ln}")
        for name, site in sites:
            if not re.search(r"\b" + name + r"\(", lines[site - 1]):
                raise ValueError(f"missing {name} at heap.c:{site}")
            rows.append((name, site, ln, actual))

    def expression(site, number, value, error, *, include=True):
        match = re.fullmatch(r"\s*E\(((\w+)\(.*)\);", lines[site - 1])
        if not match:
            raise ValueError(f"expected E invocation at heap.c:{site}")
        expr, name = match.groups()
        sites = [(name, site)] if include else []
        reply(number, f"{expr:<64} = {value} err {error}", *sites)

    # Skip the alignment print. The shrink and grow sizes are evaluated
    # through conditional operators, so a NULL result has no HeapSize call.
    for i, size in enumerate((0, 1, 15, 16, 17, 511, 512, 4096, 100000, 1048576)):
        start = 4 * i + 1
        if size in (15, 16, 17):
            reply(start + 1, "  in-place shrink 0 size -1")
        else:
            reply(start + 1, f"  in-place shrink 1 size {size // 2}",
                  ("HeapReAlloc", 17), ("HeapSize", 18))
        reply(start + 2, f"  grow size {size + 64} kept 1 zeroed 1",
              ("HeapReAlloc", 19), ("HeapSize", 24))
        expression(25, start + 3, 1, 57005)

    # Line 32 prints p != NULL for the allocation on line 31. The heap
    # creation itself has no printed result.
    reply(43, "fixed heap 0x8000 1", ("HeapAlloc", 31))
    for args in EXPRESSIONS:
        expression(*args)
    # The same expressions also occur with different outcomes. Validate
    # these neighboring rows without crediting them as successful calls.
    expression(46, 52, 0, 158, include=False)
    expression(84, 77, 0, 487, include=False)
    expression(103, 85, 0, 57005, include=False)
    return sorted(rows, key=lambda row: row[2])
