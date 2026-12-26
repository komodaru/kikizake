"""The x86 OLE probe prints the expression and HRESULT for every H invocation."""

import re


SOURCE = "df28e18b9007a528a42b6ac5a1f15cc00696563d52bece41cd0bf059eba0a26a"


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
