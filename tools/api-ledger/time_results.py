"""Successful conversions and directly reported comparisons from time-32."""

from hashlib import sha256


SOURCE = "05c12cbe27990c3a685b2f87ea392b5190d047d2a50a1b6123a5455ee2b24a86"
_C = "a111f610de2c3e435be50c4d6a0139eed1ce4bab5cf70766993af62c946d0d9f"
_STDOUT = "be8155949304761a0ec44f88121b225a30b974024d671eab11fc5647196242e5"

# A successful DOS or zone conversion prints the reverse result on the same
# line. Keep both sites. The separate st2ft back-conversion omits its BOOL.
_SITES = (
    ("SystemTimeToFileTime", 18, (1, 4, 8, 18, 20, 23)),
    ("FileTimeToSystemTime", 32, (25, 27, 29, 31, 33, 35, 38, 40)),
    ("DosDateTimeToFileTime", 39, (42, 44, 45, 49)),
    ("FileTimeToDosDateTime", 41, (42, 44, 45, 49)),
    # Equality returns zero. The error field then echoes SetLastError's marker.
    ("CompareFileTime", 114, range(52, 56)),
    ("SystemTimeToTzSpecificLocalTime", 61, range(56, 64)),
    ("TzSpecificLocalTimeToSystemTime", 65, range(56, 64)),
    ("GetDateFormatA", 131, range(64, 71)),
    ("GetDateFormatA", 135, (71,)),
    ("GetDateFormatA", 137, (74,)),
    ("GetTimeFormatA", 143, range(76, 81)),
    ("GetTimeFormatA", 146, (81,)),
    ("GetTimeFormatA", 147, (83,)),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed time source")
    if [ln for ln, _ in output] != list(range(1, 86)):
        raise ValueError("incomplete or reordered time transcript")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed time output")
    lines = source.splitlines()
    rows = []
    for name, site, answers in _SITES:
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"missing {name} at {site}")
        rows.extend((name, site, ln, output[ln - 1][1]) for ln in answers)
    return sorted(rows, key=lambda row: row[2])
