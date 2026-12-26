"""Direct x86 structure and scrollbar responses in sizes-32."""

from hashlib import sha256


SOURCE = "9bf723000dc1cfa66066e808c7b6257d05cc041d5910cc2b38dc5116ad18d5d4"
_C = "0f715b37e548b05c4d458faa5d476a81c6584c5e16079c0f76fba91606870d4d"
_STDOUT = "9de7c06fcd0caa0e5d6661e66f75ec9cfb3fa82fa9577ec294b8ff6f4a61e868"

# Select individual successful calls, excluding the compressed sweeps. The
# probe substitutes zero for err on success, so these are not last-error reads.
_SITES = (
    ("EnumDisplaySettingsA", 40, range(1, 8)),
    ("EnumDisplaySettingsA", 58, (9,)),
    ("EnumDisplaySettingsW", 40, range(10, 17)),
    ("EnumDisplaySettingsW", 58, (18,)),
    ("EnumDisplayDevicesA", 71, range(19, 28)),
    ("EnumDisplayDevicesW", 71, range(29, 38)),
    ("GetMonitorInfoA", 91, (41, 44)),
    ("GetMonitorInfoW", 91, (49, 53)),
    ("SystemParametersInfoA", 116, range(59, 63)),
    ("SystemParametersInfoW", 116, range(71, 75)),
    ("GetVersionExA", 144, (81, 84)),
    ("GetVersionExW", 144, (88, 91)),
    ("GlobalMemoryStatusEx", 157, (96,)),
    ("GlobalMemoryStatus", 166, (99, 100, 101)),
    ("SetScrollInfo", 174, (102,)),
    ("SetScrollInfo", 178, (103,)),
    ("GetScrollInfo", 185, range(104, 110)),
    ("GetScrollInfo", 194, (110,)),
    ("GetScrollPos", 196, (111,)),
    # Both range outputs changed from the initial -1. No BOOL is printed.
    ("GetScrollRange", 198, (112,)),
    # Each setter returns the old position. The separate getter prints "now".
    ("SetScrollPos", 200, (113,)),
    ("GetScrollPos", 201, (113,)),
    ("SetScrollPos", 203, (114,)),
    ("GetScrollPos", 204, (114,)),
    ("timeGetDevCaps", 213, (118, 119)),
    ("GetStartupInfoA", 222, (120,)),
    ("GetStartupInfoW", 225, (121,)),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed sizes source")
    if [n for n, _ in output] != list(range(1, 134)):
        raise ValueError("incomplete or reordered sizes recording")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed sizes output")
    lines = source.splitlines()
    rows = []
    for name, site, results in _SITES:
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"missing {name} at {site}")
        rows.extend((name, site, n, output[n - 1][1]) for n in results)
    return rows
