"""Bind x86 INI queries, enumeration and writes to their printed answers."""

from hashlib import sha256
import re


SOURCE = "835c4d332c0db4a27626ee1f90625a4f8c3c2dcead87305da8d4f05a2c02bdd3"
_C_SHA256 = "f56ca080944d69025bc270b5ac7340b8ceebf99c53085985e2a09231c8b459ca"
# Preserve whitespace, case, duplicate keys, buffer sentinels and the order
# of intervening file dumps. The dumps are not attributed to write calls.
_OUTPUT_SHA256 = "359abb59edd62f45e2c3c083a69b8f13a86fef795de1e20e4f91bb560bed5786"


def bind(source, output):
    source = source.replace("\r\n", "\n")
    if sha256(source.encode()).hexdigest() != _C_SHA256:
        raise ValueError("unreviewed ini source")
    replies = [text for _, text in output]
    if ([number for number, _ in output] != list(range(1, 95))
            or sha256("\n".join(replies).encode()).hexdigest() != _OUTPUT_SHA256):
        raise ValueError("unexpected ini transcript")
    lines = source.splitlines()
    rows = []

    def add(name, site, number, pattern):
        reply = replies[number - 1]
        if name + "(" not in lines[site - 1] or not re.fullmatch(pattern, reply):
            raise ValueError(f"ini source {site} does not match output {number}")
        rows.append((name, site, number, reply))

    # The helper prints the exact four get() arguments, including NULL vs
    # empty and leading/trailing blanks. The measured API site is line 38.
    def literal(arg):
        return "(null)" if arg == "NULL" else arg[1:-1]

    for number, statement in enumerate(lines[83:113], 1):
        sec, key, default, cap = statement.strip()[4:-2].split(", ")
        label = f"get [{literal(sec)}] {literal(key)} def {literal(default)} cap {cap}: "
        add("GetPrivateProfileStringA", 38, number, re.escape(label) + r"[0-9]+ err [0-9]+ \[.*\]")
    keys = re.findall(r'"([^"]+)"', lines[114])
    for key, number in zip(keys, range(31, 39), strict=True):
        add("GetPrivateProfileIntA", 116, number, re.escape(f"int {key} = ") + r"-?[0-9]+")
    for number, site in enumerate((120, 123, 126, 129), 39):
        label = re.fullmatch(r'    list\("([^"]+)", sb, n\);', lines[site])
        if not label:
            raise ValueError(f"missing ini list label after line {site}")
        name = "GetPrivateProfileSectionA" if site < 126 else "GetPrivateProfileSectionNamesA"
        add(name, site, number, re.escape(label[1]) + r" [0-9]+ \[.*\]")

    # E prints status and last error for each struct operation and write.
    # The last integer read uses E too, so its unsigned result is preserved.
    sites = (*range(133, 137), *range(139, 150), 160, 163, 165, 167)
    for site, number in zip(sites, (*range(43, 58), 82, 87, 91, 94), strict=True):
        match = re.fullmatch(r"    E\(((\w+)\(.*\))\);", lines[site - 1])
        if not match:
            raise ValueError(f"missing ini expression at line {site}")
        add(match[2], site, number, re.escape(f"{match[1]:<76} = ") + r"[0-9]+ err [0-9]+")
    add("GetPrivateProfileStringA", 158, 81, r"missing file: [0-9]+ err [0-9]+ \[dflt\]")
    return sorted(rows, key=lambda row: row[2])
