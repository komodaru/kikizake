"""Reviewed DirectDraw 7 results from the x86 d3d7state probe."""

from hashlib import sha256
import re


SOURCE = "3e9feca057f9bbd58d181c014d8608af1a40da525cd26bd7f65feeed04fb96d4"
_C = "d9bd058f5aaea6408fea228e2d98b2e250e6c693f0cbebf2fd7f33e6a7784a1c"
_STDOUT = "845e2b1ce1d2b51af3045a21a53d4896b53c93a762a70d6de70c3f7b18846a15"

# (stdout line, API call in the C source, exact observed result)
# surfaces() prints an additional HRESULT on failure. Verify the entire
# transcript, and count only the enumeration where n changed from zero.
# The two z16 creations share zbuffer(), not surface()'s call on line 30.
# The row read is guarded by SUCCEEDED(Lock); Unlock has no printed reply.
# The Direct3D 7 interfaces have no keys in the current Win32 catalog.
_RESULTS = (
    (5, 75, "surfaces with a render target 1"),
    (27, 46, "CreateSurface z16 0"),
    (28, 182, "DEPTHFILL 0"),
    (29, 184, "depth row 3: 0000 1234 1234 0000"),
    (37, 46, "CreateSurface z16 0"),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed d3d7state source")
    if [ln for ln, _ in output] != list(range(1, 46)):
        raise ValueError("incomplete or reordered d3d7state transcript")
    text = "\n".join(value for _, value in output)
    if sha256(text.encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed d3d7state output")

    lines = source.splitlines()
    rows = []
    for ln, site, expected in _RESULTS:
        _, reply = output[ln - 1]
        calls = re.findall(r"\b(IDirectDraw(?:Surface)?7_\w+)\(", lines[site - 1])
        if len(calls) != 1 or reply != expected:
            raise ValueError(f"unexpected d3d7state binding at {site} -> {ln}")
        rows.append((calls[0], site, ln, reply))
    return rows
