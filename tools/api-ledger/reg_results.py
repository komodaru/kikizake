"""Bind direct REG status and query results to the reviewed x86 calls."""

from hashlib import sha256
import re


SOURCE = "0222f8725b53820f4f22b152dcbbfa0585e8bb960951c3cd25113be74fe79c74"
_C_SHA256 = "4dc7423293fb7a0224f14990ce221861d3648ddbd934924c9d0ab7a1199b6640"
# QueryW omits the value name. Pin the ordered transcript, including the
# dispositions separating repeated creates and the auxiliary length lines.
_OUTPUT_SHA256 = "245ce547a5ce04894dd3a4ff6f7373b073c40f0a2315f11731b49e85cfe09c40"

# Output lines containing the expansion string, nested path spellings or
# the numeric handle used for the invalid-key check do not enter the ledger.
_EXCLUDE = {12, 39, 126, 134, 135, 147}


def bind(source, output):
    source = source.replace("\r\n", "\n")
    if sha256(source.encode()).hexdigest() != _C_SHA256:
        raise ValueError("unreviewed reg source")
    replies = [text for _, text in output]
    if ([number for number, _ in output] != list(range(1, 151))
            or sha256("\n".join(replies).encode()).hexdigest() != _OUTPUT_SHA256):
        raise ValueError("unexpected reg transcript")
    lines = source.splitlines()
    rows = []

    def add(name, site, number, pattern):
        reply = replies[number - 1]
        if name + "(" not in lines[site - 1] or not re.fullmatch(pattern, reply):
            raise ValueError(f"reg source {site} does not match output {number}")
        if number not in _EXCLUDE:
            rows.append((name, site, number, reply))

    # E prints the unevaluated expression and the status. Line 84 runs
    # once per subkey. Repeated deletes have different status codes.
    calls = []
    for site, statement in enumerate(lines, 1):
        match = re.search(r"\bE\(((Reg\w+)\(.*?\))\);", statement)
        if match:
            calls.extend([(site, *match.groups())] * (5 if site == 84 else 1))
    statuses = [i for i, text in enumerate(replies, 1) if text.startswith("Reg")]
    for (site, expr, name), number in zip(calls, statuses, strict=True):
        add(name, site, number, re.escape(f"{expr:<70} = ") + r"[0-9]+")

    # Query helpers each have one API call. The loop order supplies the
    # identity of a wide string even when two query lengths coincide.
    names = re.findall(r'"([^"]*)"|\b(NULL)\b', lines[60])
    queries = [(name if not null else "(default)", cap) for name, null in names for cap in (256, 2, 999)]
    queries.extend([("wide", 256), ("wide", 3), ("(default)", 256)])
    fields = r": [0-9]+ type [0-9]+ size [0-9]+:(?: [0-9a-f]{2})*"
    for (key, cap), number in zip(queries, (*range(21, 69), 80, 81, 132), strict=True):
        add("RegQueryValueExA", 17, number, re.escape(f"query {key} ({cap})") + fields)
    for number, cap in enumerate((256, 3) * 5, 69):
        add("RegQueryValueExW", 27, number, re.escape(f"queryw ({cap})") + fields)

    for index in range(5):
        suffix = r"0 \S+ len [0-9]+" if index < 4 else "259"
        add("RegEnumKeyExA", 89, 98 + index, f"key {index}: " + suffix)
    for index in range(16):
        suffix = r"0 \[[^]]*\] len [0-9]+ type [0-9]+ size [0-9]+" if index < 15 else "259"
        add("RegEnumValueA", 99, 105 + index, f"value {index}: " + suffix)
    return sorted(rows, key=lambda row: row[2])
