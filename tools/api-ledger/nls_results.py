"""Bind printed x86 code-page, comparison and text results to nls.c."""

from hashlib import sha256
import re


SOURCE = "e88c77936be842fb974b9536d047f3e29406bc0970f182ec68330cccb7779165"
_C = "d158a259a5620be6faf6a446af522b5e71416a91a72f33ac7d8e5b766a1d507c"
# A single row can contain several unlabeled results. Pin their order and
# the exact recorded inputs, including all repeated conversions and flags.
_TRANSCRIPT = "9b9efc7be5cb88128b1864b9d9ab920bd91899c6ee2927f699737eb8abd2dda1"


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed nls source")
    if [ln for ln, _ in output] != list(range(1, 105)):
        raise ValueError("incomplete or reordered nls output")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _TRANSCRIPT:
        raise ValueError("unexpected nls transcript")
    lines = source.splitlines()
    rows = []

    def add(number, name, *sites):
        for site in sites:
            if not re.search(r"\b" + name + r"\(", lines[site - 1]):
                raise ValueError(f"missing {name} at nls.c:{site}")
            rows.append((name, site, *output[number - 1]))

    for ln, text in output[:34]:
        # The converted length and the size-only query are both printed.
        add(ln, "MultiByteToWideChar", 11, 12)
        if " -> 0 need " in text:
            add(ln, "GetLastError", 14)
    for ln, text in output[34:61]:
        add(ln, "WideCharToMultiByte", 21)
        if " -> 0 used " in text:
            add(ln, "GetLastError", 23)
    add(62, "WideCharToMultiByte", 53)
    add(62, "GetLastError", 54)
    add(63, "IsDBCSLeadByteEx", 57)
    add(64, "GetCPInfo", 61)
    # Each cell has three shifted CompareStringA results and two signs.
    for ln, text in output[64:86]:
        if not re.fullmatch(f"cmp {ln - 65}:" + r"(?: [012]{5}){22}", text):
            raise ValueError("incomplete nls comparison matrix")
        add(ln, "CompareStringA", 73, 74, 75)
        add(ln, "lstrcmpA", 76)
        add(ln, "lstrcmpiA", 76)
    add(87, "CompareStringW", 82, 83)
    for ln in range(88, 96):
        add(ln, "LCMapStringW", 91)
    add(96, "LCMapStringA", 95)
    add(97, "CharUpperA", 100)
    add(98, "CharLowerA", 102)
    add(99, "CharNextA", 104)
    add(99, "CharNextExA", 104)
    add(100, "IsCharAlphaA", 105)
    add(100, "IsCharAlphaW", 105)
    add(101, "wsprintfA", 109)
    add(103, "GetStringTypeW", 117)
    add(104, "GetStringTypeW", 119)
    return rows
