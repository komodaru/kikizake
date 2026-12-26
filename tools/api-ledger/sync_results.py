"""Successful, non-pointer observations in the published x86 sync probe."""

from hashlib import sha256
import re


# golden/probes/sync-32/src and the corresponding probes/src/sync.c text.
SOURCE = "d6fda6437a7b5788e7fcf3fc01d1fda78ab55c2d11003cba2290c762aa5ac4b9"
TEXT_SHA256 = "1d93cb0d84b19a5ab15bd28f1a4d5599c19414d770e8b7c9bccd80e6a99f8d0b"

# (return value, last error, (source line, stdout line) pairs). E resets the
# error to 0xdead before evaluating its argument, including GetLastError().
# Use positions for repeated expressions and the two successful W calls on
# line 80. Omit timeouts, failed calls, pointer data, pseudo-handle literals,
# spin counts, uncatalogued intrinsics and the SwitchToThread comparison.
OBSERVED = (
    (1, 57005, (
        (24, 2), (29, 7), (31, 9), (33, 11), (34, 12), (39, 14), (41, 16),
        (56, 26), (57, 27), (58, 28), (65, 32), (69, 36), (70, 37), (76, 38),
        (89, 51), (91, 53), (106, 64), (113, 70), (114, 71), (116, 73),
        (118, 75), (119, 76), (121, 78), (130, 84), (141, 89), (142, 90),
        (148, 93), (167, 106), (171, 110), (178, 114), (179, 116), (181, 118),
        (184, 121), (189, 124), (191, 126), (193, 129), (196, 132),
    )),
    (0, 57005, (
        (25, 3), (27, 5), (28, 6), (35, 13), (42, 17), (43, 18), (50, 23),
        (54, 24), (55, 25), (63, 31), (68, 35), (80, 44), (80, 45), (117, 74),
        (120, 77), (128, 82), (129, 83), (131, 85), (135, 87), (182, 119),
        (183, 120), (185, 123), (190, 125), (192, 128), (200, 136),
    )),
    (128, 57005, ((67, 34),)),  # WAIT_ABANDONED transfers mutex ownership.
    (57005, 57005, ((87, 50), (98, 59))),
    (1, 183, ((97, 58),)),  # Existing named mutex, non-NULL result.
    (1, 0, ((99, 60), (100, 61), (102, 63), (127, 81), (134, 86))),
    (2, 57005, ((180, 117), (194, 130))),
)

# Only these two printed predicates read a local initialized by an earlier
# call. Neither variable is reassigned before its predicate.
INITIALIZERS = {
    89: ("n2 != NULL", 88, "CreateEventA"),
    167: ("k != TLS_OUT_OF_INDEXES", 166, "TlsAlloc"),
}


def bind(source, output):
    if sha256(source.encode("utf-8")).hexdigest() != TEXT_SHA256:
        raise ValueError("unreviewed sync probe source")
    if [ln for ln, _ in output] != list(range(1, 138)):
        raise ValueError("incomplete or reordered sync output")
    lines = source.splitlines()
    rows = []
    for value, error, sites in OBSERVED:
        for site, number in sites:
            # All three invocations on line 80 have identical arguments.
            match = re.search(r"\b(E|W)\((.*?)\);", lines[site - 1])
            if not match:
                raise ValueError(f"missing sync expression at line {site}")
            macro, expr = match.groups()
            call = site
            if macro == "W":
                name = "WaitForSingleObject"
                expr = f"{name}({expr.replace('INFINITE', '0xffffffff')})"
            elif site in INITIALIZERS:
                predicate, call, name = INITIALIZERS[site]
                if expr != predicate or f" {expr.split()[0]} = {name}(" not in lines[call - 1]:
                    raise ValueError(f"unexpected sync initializer at line {call}")
            else:
                function = re.fullmatch(r"(\w+)\(.*\)(?: != NULL)?", expr)
                if not function:
                    raise ValueError(f"unexpected sync call at line {site}")
                name = function[1]
            ln, reply = output[number - 1]
            if reply != f"{expr:<70} = {value} err {error}":
                raise ValueError(f"unexpected sync reply at line {ln}")
            rows.append((name, call, ln, reply))
    return sorted(rows, key=lambda row: row[2])
