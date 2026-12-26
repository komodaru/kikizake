"""Direct boundary positions and UText status results in icubrk-32."""

from hashlib import sha256


SOURCE = "d5c7581d53528a32099a6dc7573740e830f799de7c7dc4f61494172e7a1a9a80"
_C = "443136467e5e7fb725b05483095d9e1c83dfb7bdeab0d9c449a73c6501048993"
_STDOUT = "498b43dec0f33dfa44eb4bad359bb93d5ef603519c3dc7134be84338647be164"

# Each walk prints the status from open/set, then current and every next
# except the terminating -1. ICU warnings (-127/-128) still yield iterators.
_WALKS = (*range(3, 36), 42, 45, 47)
_SITES = (
    (64, "ubrk_open", range(3, 35)),
    (98, "ubrk_open", (35,)),
    (55, "ubrk_current", _WALKS),
    (56, "ubrk_next", tuple(n for n in _WALKS if n not in range(31, 35))),
    # A repeated call on one source line sharing one output is one reference.
    (102, "ubrk_next ubrk_current ubrk_previous", (36,)),
    (104, "ubrk_first ubrk_previous ubrk_current ubrk_last", (37,)),
    (106, "ubrk_following ubrk_current", (38,)),
    (108, "ubrk_preceding ubrk_current", (39,)),
    (111, "ubrk_isBoundary ubrk_current", (40,)),
    (120, "utext_openUChars", (41,)),
    (122, "ubrk_setUText", (42,)),
    (125, "utext_close", (43,)),
    (128, "utext_openUChars", (44,)),
    (130, "ubrk_setUText", (45,)),
    (133, "utext_close", (46,)),
    (136, "ubrk_setText", (47,)),
    # Unlike walk(), the no-text probe prints the terminating next directly.
    (150, "ubrk_open", (50,)),
    (151, "ubrk_current ubrk_next", (50,)),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed icubrk source")
    if [n for n, _ in output] != list(range(1, 52)):
        raise ValueError("incomplete or reordered icubrk recording")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed icubrk output")
    lines = source.splitlines()
    rows = []
    for site, names, results in _SITES:
        for name in names.split():
            if name + "(" not in lines[site - 1]:
                raise ValueError(f"missing {name} at {site}")
            rows.extend((name, site, n, output[n - 1][1]) for n in results)
    return sorted(rows, key=lambda row: row[2])
