"""Direct HRESULTs and non-sentinel results in the x86 state-block probe."""

from hashlib import sha256
import re


SOURCE = "19ac8d276b0bc8b8d80b9f1d510577698d2b15e3463e1f1c2b3dad343330940e"
_C = "3cdf19b1ee93dd32c873b7d67f442e2651f18f0c7cb74468578b277881d6c8b7"

# held() prints '1' for get(i) == a. Each selected ALL predicate is true.
# In every helper below the observed field is initialized to zero and
# zero cannot satisfy the comparison. For freq the getter subtracts one,
# for fvf it compares with D3DFVF_XYZRHW, and lon uses !!b.
# Do not infer a successful setter, Apply, Capture or an unprinted HRESULT.
# (output line, held site, helper, zero initializer, call site, expected row)
_HELD = (
    (378, 206, "freq", "UINT f = 0;", 95, "freq 0 all 1 pixel 0 vertex 1"),
    (383, 211, "fvf", "DWORD f = 0;", 125, "fvf 0 all 1 pixel 0 vertex 1"),
    (384, 212, "vsf", "float f[4] = { 0 };", 127, "vsf 0 all 1 pixel 0 vertex 1"),
    (386, 214, "psf", "float f[4] = { 0 };", 129, "psf 0 all 1 pixel 1 vertex 0"),
    (445, 224, "vsi", "int n[4] = { 0 };", 131, "vsi 0 all 1 pixel 0 vertex 1"),
    (446, 225, "psi", "int n[4] = { 0 };", 133, "psi 15 all 1 pixel 1 vertex 0"),
    (447, 226, "vsb", "BOOL b = 0;", 135, "vsb 0 all 1 pixel 0 vertex 1"),
    (448, 227, "psb", "BOOL b = 0;", 137, "psb 15 all 1 pixel 1 vertex 0"),
    (458, 237, "lon", "BOOL b = 0;", 149, "lightenable 2 all 1 pixel 0 vertex 1"),
    (459, 238, "clip", "float p[4] = { 0 };", 151, "clipplane 1 all 1 pixel 0 vertex 0"),
)

_REPLIES = (
    # GetNPatchMode returns the value directly. The ALL result tests that
    # its DWORD conversion equals the fixed input 3 (held at line 239).
    (460, "npatch 0 all 1 pixel 0 vertex 1", 153),
    (461, "light made after the block: GetLight 0 range 6", 247),
    (462, "BeginStateBlock 0", 256),
    (467, "EndStateBlock 0", 264),
    (474, "EndStateBlock of nothing 0", 286),
    (481, "CreateStateBlock type 0 0", 318),
    # get_rs and get_vsf each initialize their output to zero. The printed
    # nonzero values are direct results. The texture predicate is separate.
    (470, "Apply recorded: ZENABLE 1 ALPHAREF 20 texture 0 is the new one 1", 64),
    (475, "Apply of nothing: ALPHAREF 50", 64),
    (476, "Apply of a state set twice: ALPHAREF 61 vsf 7 9 vsf 8 1", 64, 127),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed d3d9sb source")
    if [ln for ln, _ in output] != list(range(1, 484)):
        raise ValueError("incomplete or reordered d3d9sb transcript")
    lines = source.splitlines()
    rows = []

    def reply(number, expected, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected d3d9sb reply at {ln}")
        for site in sites:
            calls = re.findall(r"\b(IDirect3DDevice9_\w+)\(", lines[site - 1])
            if len(calls) != 1:
                raise ValueError(f"ambiguous d3d9sb call at {site}")
            rows.append((calls[0], site, ln, text))

    for number, origin, helper, initializer, site, expected in _HELD:
        label, index = expected.split()[:2]
        args = f'"{label}", {index}, set_{helper}, get_{helper}, '
        if lines[origin - 1].strip() not in (f"held({args}1, 0);", f"held({args}3, 4);"):
            raise ValueError(f"unexpected d3d9sb inputs at {origin}")
        if f"get_{helper}(int i)" not in lines[site - 1] or initializer not in lines[site - 1]:
            raise ValueError(f"missing d3d9sb initializer at {site}")
        reply(number, expected, site)
    for args in _REPLIES:
        reply(*args)
    return sorted(rows, key=lambda row: row[2])
