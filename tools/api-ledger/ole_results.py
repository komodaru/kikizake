"""The x86 OLE probe prints the expression and HRESULT for every H invocation."""

import re


SOURCE = "df28e18b9007a528a42b6ac5a1f15cc00696563d52bece41cd0bf059eba0a26a"

# One probe is one behavioral case. Match the printed result, including
# failures and NULL cases, to the particular call that supplied the value.
PRINTED = (
    (r"hglobal size >= 4: [01] first ello", (92, "GlobalSize"), (92, "GlobalLock")),
    (r"StringFromGUID2 short [0-9]+", (122, "StringFromGUID2")),
    (r"realloc ok [01] zero alloc [01]", (131, "CoTaskMemRealloc"), (132, "CoTaskMemAlloc")),
    (r"dims [0-9]+ elem [0-9]+ features [0-9a-f]+", (139, "SafeArrayGetDim"), (139, "SafeArrayGetElemsize")),
    (r"create bad vt [01]", (167, "SafeArrayCreate")),
    (r"realloc [01] len [0-9]+", (172, "SysReAllocString"), (173, "SysStringLen")),
    (r"realloclen [01] len [0-9]+", (174, "SysReAllocStringLen"), (175, "SysStringLen")),
    (r"VarBstrCmp(?: -?[0-9]+){5}", (178, "VarBstrCmp")),
    (r"SysStringByteLen null [0-9]+ alloc null [01]", (181, "SysStringByteLen"), (181, "SysAllocString")),
)


def bind(source, output):
    rows = hresults(source, output)
    lines = source.splitlines()
    for pattern, *sites in PRINTED:
        matches = [(ln, s) for ln, s in output if re.fullmatch(pattern, s)]
        if len(matches) != 1:
            raise ValueError(f"missing or ambiguous OLE reply for {sites}")
        for line, name in sites:
            if not re.search(r"\b" + name + r"\(", lines[line - 1]):
                raise ValueError(f"missing OLE call {name} at line {line}")
            rows.append((name, line, *matches[0]))

    # The three results for each variant pair must have the same input tags.
    variants = [(ln, s) for ln, s in output if s.startswith(("add ", "mul ", "cmp "))]
    operations = (("VarAdd", 188, "add", "+"), ("VarMul", 191, "mul", "*"), ("VarCmp", 194, "cmp", ","))
    pairs = ((3, 5), (3, 8), (8, 8), (3, 11), (2, 2), (17, 17), (11, 11), (8, 5))
    if len(variants) != len(pairs) * len(operations):
        raise ValueError("incomplete OLE variant matrix")
    expected = ((a, b, *op) for a, b in pairs for op in operations)
    for (ln, reply), (a, b, name, line, verb, sep) in zip(variants, expected, strict=True):
        suffix = r"-?[0-9]+" if verb == "cmp" else r'[0-9a-f]{8} vt [0-9]+ (?:"[0-9]+"|-?[0-9]+(?:\.[0-9]+)?)'
        if not re.fullmatch(re.escape(f"{verb} {a}{sep}{b} ") + suffix, reply):
            raise ValueError(f"unexpected OLE variant reply at line {ln}")
        rows.append((name, line, ln, reply))
    return rows


def hresults(source, output):
    calls = []
    for ln, line in enumerate(source.splitlines(), 1):
        if line.startswith("#"):
            continue
        for match in re.finditer(r"\bH\((.*?)\);", line):
            expr = match[1]
            # Both receivers are IStream pointers. Check the explicit this
            # argument too, before resolving inherited methods in Win32Metadata.
            method = re.fullmatch(r"([sc])->lpVtbl->(\w+)\(\1(?:, .*)?\)", expr)
            if method:
                symbol = "IStream_" + method[2]
            elif function := re.fullmatch(r"(\w+)\(.*\)", expr):
                symbol = function[1]
            else:
                raise ValueError(f"unknown OLE expression at line {ln}")
            calls.append((symbol, ln, expr))
    replies = [(ln, s) for ln, s in output if " = " in s]
    if not calls or len(calls) != len(replies):
        raise ValueError("OLE call/result count mismatch")
    rows = []
    for (symbol, line, expr), (ln, result) in zip(calls, replies, strict=True):
        if not re.fullmatch(re.escape(f"{expr:<70} = ") + r"[0-9a-f]{8}", result):
            raise ValueError(f"OLE expression or HRESULT mismatch at output line {ln}")
        rows.append((symbol, line, ln, result))
    return rows
