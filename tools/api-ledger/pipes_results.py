"""x86 pipe operations, preserving returned byte counts and error fields."""

from hashlib import sha256
import re


SOURCE = "6fe1434b70d34afc2dc6b40e8e67631c3e4bd6e725b50811cc66545bc90be59e"
_TEXT = "a885db3b14344aaab76b5fe1bdfe3902e4049254324107f5f61bd25bbc12e259"
_OUTPUT = "e10e30788dcc5ac21fa2f6a06696100413c58da0bc2720703d568e6a2d71896a"

# Helpers carry the actual call. The E macro prints its argument at the
# call site; a combined validity check does not name a single operation.
_HELPERS = (
    ("peek ", 20, "PeekNamedPipe"),
    ("read(", 27, "ReadFile"),
    ("write ", 33, "WriteFile"),
    ("client masu_probe_", 38, "CreateFileA"),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed pipe probe source")
    if [ln for ln, _ in output] != list(range(1, 122)):
        raise ValueError("incomplete pipe probe")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _OUTPUT:
        raise ValueError("unreviewed pipe output")
    lines = source.splitlines()
    calls = iter((i, line.strip()[2:-2]) for i, raw in enumerate(lines, 1)
                 if (line := raw.split("/*")[0].strip()).startswith("E("))
    rows = []
    for ln, text in output:
        if " = " in text:
            expr = text.rsplit(" = ", 1)[0].rstrip()
            site, expected = next(calls, (None, None))
            if expr != expected:
                raise ValueError(f"mismatched pipe expression at {ln}")
            match = re.match(r"(\w+)\(", expr)
            if match and ln not in (20, 21):
                rows.append((match[1], site, ln, text))
        else:
            for prefix, site, api in _HELPERS:
                if text.startswith(prefix):
                    if api + "(" not in lines[site - 1]:
                        raise ValueError("missing pipe helper")
                    rows.append((api, site, ln, text))
    if next(calls, None):
        raise ValueError("missing pipe expression")
    return rows
