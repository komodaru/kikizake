"""x86 condition masks, argument checks and SSPI table identity predicates."""

from hashlib import sha256
import re


SOURCE = "456747a08e3f0c1ba1f343e8b380b41278784fbe69a3822fe4bd91404582b0a6"
_C = "50c046ec29755e8cfeb392d1bb2d5d94835930e2fdac129a5cd3f7adb36cda20"
# Only the first 108 lines: both fixed input masks for all 12 x 9 cases.
_MASKS = "a7e3b63207a7d074e7550403836f140207d6038c9577aa73973ae8b4a484b052"
_TYPES = (1, 2, 4, 8, 16, 32, 64, 128, 3, 129, 0, 256)
_ARGUMENTS = (
    "no types: 0 160",
    "no mask: 1",
    "mask of another field: 1",
    "condition 0 for minor: 1",
    "condition 0 for minor, minor+1: 0 1150",
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed versions source")
    if [ln for ln, _ in output] != list(range(1, 2640)):
        raise ValueError("incomplete or reordered versions transcript")
    if sha256("\n".join(text for _, text in output[:108]).encode()).hexdigest() != _MASKS:
        raise ValueError("unexpected condition masks")
    rows = []
    for ln, text in output[:108]:
        index, condition = divmod(ln - 1, 9)
        field = _TYPES[index]
        flag = hex(field) if field else "0"
        if not re.fullmatch(f"mask {flag} {condition}:" + r"(?: [0-9a-f]{16}){2}", text):
            raise ValueError(f"invalid version mask row {ln}")
        for site in (52, 53):
            rows.append(("VerSetConditionMask", site, ln, text))

    # verify() selects the A or W entry point. Only show()'s FALSE arm
    # reads the error; version numbers and suite membership are excluded.
    for suffix, site, start in (("A", 37, 1354), ("W", 25, 2604)):
        for i, expected in enumerate(_ARGUMENTS):
            ln, text = output[start - 1 + i]
            if text != f"{suffix} {expected}":
                raise ValueError(f"unexpected version argument reply at {ln}")
            rows.append(("VerifyVersionInfo" + suffix, site, ln, text))
            if ": 0 " in text:
                rows.append(("GetLastError", 20, ln, text))

    for suffix, first, second, number in (("A", 144, 146, 2609), ("W", 145, 147, 2610)):
        ln, text = output[number - 1]
        api = "InitSecurityInterface" + suffix
        if text != f"{api}: table, again same 1":
            raise ValueError(f"unexpected SSPI identity reply at {ln}")
        for site in (first, second):
            rows.append((api, site, ln, text))
    return rows
