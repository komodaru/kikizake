"""Fixed rectangle and live-window observations from the x86 user probe."""

from hashlib import sha256
import re


SOURCE = "045a1731e97362b3b6abcc7e41eee7c066c0412114099bede48fee0b836d53ce"
_C = "7dbaacbbcb33e3e5a14c0d024e5d5d730f97b125fab2d693eee53956a90b1e90"

# A false predicate or an empty intersection is itself a result. Include
# the printed rectangle, not just the predicate, for the three set operations.
_RECTANGLES = (
    (19, "IntersectRect", "intersect 1  5,5,10,10"),
    (20, "IntersectRect", "intersect-empty 0  0,0,0,0"),
    (21, "IntersectRect", "intersect-inv 0  0,0,0,0"),
    (23, "IntersectRect", "intersect-apart 0  0,0,0,0"),
    (25, "IntersectRect", "intersect-touch 0  0,0,0,0"),
    (26, "UnionRect", "union 1  0,0,15,15"),
    (27, "UnionRect", "union-empty 1  0,0,10,10"),
    (28, "UnionRect", "union-both-empty 0  0,0,0,0"),
    (29, "UnionRect", "union-inv 1  0,0,10,10"),
    (31, "SubtractRect", "subtract-top 1  0,4,10,10"),
    (32, "SubtractRect", "subtract-hole 1  0,0,10,10"),
    (33, "SubtractRect", "subtract-left 1  4,0,10,10"),
    (34, "SubtractRect", "subtract-all 0  0,0,0,0"),
    (35, "OffsetRect", "offset -3,7,7,17"),
    (36, "InflateRect", "inflate 6,-2,4,12"),
)

# E resets the last error, evaluates the expression and prints both fields.
# (source line, output line, return value, last error). Avoid class atoms,
# desktop geometry, clock-dependent events, property values and invalid HWNDs.
_EXPRESSIONS = (
    (41, 26, 1, 57005), (42, 28, 1, 57005),
    (166, 52, 1, 57005),
    (182, 63, 1, 57005), (184, 65, 1, 57005), (186, 67, 1, 57005),
    (187, 69, 80347136, 57005), (188, 70, 256, 57005),
    (189, 71, 0, 57005), (190, 72, 5, 57005), (191, 73, 1, 57005),
    (196, 78, 80347136, 57005), (198, 79, -2080374784, 57005),
    (205, 89, 1, 57005), (207, 92, 1, 57005),
    (209, 94, 77, 57005), (210, 96, 1, 57005),
    (213, 97, 3, 57005), (214, 99, 1, 57005),
    (223, 103, 524288, 57005), (225, 104, 1, 57005), (226, 106, 1, 57005),
    (228, 110, 0, 57005), (232, 112, 524296, 57005),
    (233, 113, 1, 57005), (234, 115, 0, 57005),
    (257, 138, 0, 57005), (258, 142, 24, 57005), (259, 143, 0, 57005),
    (261, 147, 1, 0), (265, 150, 1, 57005),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed user source")
    if [ln for ln, _ in output] != list(range(1, 152)):
        raise ValueError("incomplete or reordered user transcript")
    lines = source.splitlines()
    rows = []

    def check(number, expected, name, site):
        ln, text = output[number - 1]
        if text != expected or not re.search(r"\b" + name + r"\(", lines[site - 1]):
            raise ValueError(f"unexpected user result for {name} at {ln}")
        rows.append((name, site, ln, text))

    def expression(site, number, value, error, index=0):
        calls = re.findall(r"\bE\((.*?)\);", lines[site - 1])
        if index >= len(calls):
            raise ValueError(f"missing user expression at {site}")
        expr = calls[index]
        check(number, f"{expr:<64} = {value} err {error}", expr.split("(")[0], site)

    for number, (site, name, expected) in enumerate(_RECTANGLES, 1):
        check(number, expected, name, site)
    for site, start, values in ((37, 16, (1, 1, 0)), (38, 19, (1, 0))):
        for i, value in enumerate(values):
            expression(site, start + i, value, 57005, i)
    for i, reply in enumerate(("0,0 1", "9,9 1", "10,5 0", "5,10 0", "-1,0 0")):
        check(21 + i, "ptinrect " + reply, "PtInRect", 40)
    for args in _EXPRESSIONS:
        expression(*args)
    # The only assignment to h between creation and the predicate is its
    # initializer. E(h != NULL) prints the predicate, never the HWND itself.
    if "HWND h = CreateWindowExA(" not in lines[174] or lines[176].strip() != "E(h != NULL);":
        raise ValueError("unexpected window creation predicate")
    check(61, f"{'h != NULL':<64} = 1 err 57005", "CreateWindowExA", 175)
    check(27, "empty 0,0,0,0", "SetRectEmpty", 41)
    check(29, "copy 5,5,15,15", "CopyRect", 42)
    check(98, "text new", "GetWindowTextA", 213)
    check(100, "text n", "GetWindowTextA", 214)
    check(105, "got 0x405 3", "PeekMessageA", 225)
    check(107, "got 0x402 2", "PeekMessageA", 226)
    check(114, "got 0x406 6", "GetMessageA", 233)
    check(116, "got 0x12 3", "GetMessageA", 234)
    return sorted(rows, key=lambda row: row[2])
