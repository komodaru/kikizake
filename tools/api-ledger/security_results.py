"""x86 results for well-known SID constants and in-memory ACLs only."""

from hashlib import sha256
import re


SOURCE = "ea8e0efbf42fee74f8a3e621f87e81624b958deb59999c461a1bbc1d832eb26f"
_C = "c98f116528a1ac2f5893199c2ed400addd02d3b9ff3f623549ac2948392eb872"

# E(expr) resets last error to 0xdead. Site and output line distinguish
# identical expressions, e.g. the first and second insert in the small ACL.
# Only fixed input structures are used. Neither account information nor
# token, privilege, service or access-check results enter this selection.
_SUCCESS = (
    (52, 9),
    (62, 15), (64, 17), (65, 18), (67, 22), (68, 23), (70, 24),
    (72, 25), (73, 26), (74, 27), (75, 28), (77, 36),
    (81, 38), (82, 39), (90, 44), (94, 45),
    (150, 76), (151, 77), (153, 78), (154, 79),
    (155, 80), (156, 81), (157, 82), (158, 83),
)

# acl_info prints revision and size from separate GetAclInformation calls.
_ACLS = (
    (16, "empty", 8, 248, ()),
    (19, "allow admins, deny everyone 2", 52, 204, ((0, 24, 0x10000000), (1, 20, 2))),
    (29, "after AddAce", 132, 124, (
        (0, 20, 16), (0, 24, 0x10000000), (0, 20, 16), (1, 20, 2), (0, 20, 16), (0, 20, 16),
    )),
    (42, "small", 32, 8, ((0, 24, 1),)),
    (46, "two at once", 48, 80, ((0, 20, 16), (0, 20, 32))),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed security source")
    if [ln for ln, _ in output] != list(range(1, 123)):
        raise ValueError("incomplete or reordered security transcript")
    lines = source.splitlines()
    rows = []

    def reply(number, expected, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected security reply at {ln}")
        for name, site in sites:
            if not re.search(r"\b" + name + r"\(", lines[site - 1]):
                raise ValueError(f"missing {name} at security.c:{site}")
            rows.append((name, site, ln, text))

    def expression(site, number, value, error):
        match = re.fullmatch(r"\s*E\(((\w+)\(.*\))\);", lines[site - 1])
        if not match:
            raise ValueError(f"missing security expression at {site}")
        expr, name = match.groups()
        reply(number, f"{expr:<72} = {value} (err {error})", (name, site))

    for site, number in _SUCCESS:
        expression(site, number, 1, 57005)
    expression(50, 8, 0, 0)
    expression(53, 10, 1, 0)
    expression(55, 12, 16, 57005)
    expression(159, 84, 116, 57005)
    reply(5, "lengths 16 12 12 valid 1 1", ("GetLengthSid", 46), ("IsValidSid", 46))
    reply(7, "subauthorities 2 last 544", ("GetSidSubAuthorityCount", 49), ("GetSidSubAuthority", 49))
    for number, label, used, free, entries in _ACLS:
        reply(number, f"{label}: revision 2 aces {len(entries)} in use {used} free {free} valid 1",
              ("GetAclInformation", 17), ("GetAclInformation", 18), ("IsValidAcl", 19))
        for i, (kind, size, mask) in enumerate(entries):
            # The SID begins after the four-byte ACE_HEADER and four-byte mask.
            reply(number + 1 + i, f"  ace {i} type {kind} flags 00 size {size} mask {mask:08x} sid-len {size - 8}",
                  ("GetAce", 22), ("GetLengthSid", 24))
    return sorted(rows, key=lambda row: row[2])
