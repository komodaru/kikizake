"""Direct x86 MMIO results and the synthetic RIFF file's final readback."""

from hashlib import sha256


SOURCE = "9f7a3b4881c43fc2d596cb6459dcf8344fe5e57bd7b31eb4b38c4dae2e9f63db"
_C = "dc2dd5a915b72e34cf091e662c5963b4d57e872011d59934c4f8f7c6b8bba7ce"
_STDOUT = "306ca7e8d88ca532dbd4cb2499dd68ba0ee9d7153de138f7e70b8756292b2cb2"

# walk() emits 18 lines for each of memory, file, buffered file. Only
# successful chunk operations and separate current-position queries are
# included. The four seeks inside a single printf mix outcomes.
_WALK = (
    ("mmioDescend", 27, 0),
    ("mmioDescend", 28, 1),
    ("mmioRead", 30, 2),
    ("mmioSeek", 31, 2),
    ("mmioAscend", 32, 3),
    ("mmioSeek", 33, 4),
    ("mmioDescend", 34, 5),
    ("mmioAscend", 35, 6),
    ("mmioSeek", 36, 7),
    ("mmioDescend", 38, 8),
    ("mmioDescend", 40, 9),
    ("mmioAscend", 41, 10),
    ("mmioAscend", 42, 11),
    ("mmioDescend", 44, 12),
    ("mmioRead", 46, 13),
    ("mmioRead", 49, 13),  # EOF after the short read
    ("mmioSeek", 54, 16),
)

_SITES = (
    ("mmioStringToFOURCCA", 62, 1),
    ("mmioOpenA", 69, 2),
    *((name, site, start + offset) for start in (3, 24, 43) for name, site, offset in _WALK),
    ("mmioGetInfo", 74, 21),
    ("mmioClose", 76, 22),
    ("mmioOpenA", 84, 23),
    ("mmioOpenA", 88, 42),
    ("mmioOpenA", 95, 62),
    ("mmioCreateChunk", 101, 63),
    ("mmioCreateChunk", 103, 64),
    ("mmioWrite", 104, 65),
    ("mmioAscend", 105, 66),
    ("mmioWrite", 109, 67),
    ("mmioAscend", 110, 68),
    ("mmioAscend", 111, 69),
    ("mmioClose", 112, 70),
    # Only the count and bytes from ReadFile are printed, not its BOOL.
    ("ReadFile", 116, 71),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mmio source")
    if [n for n, _ in output] != list(range(1, 72)):
        raise ValueError("incomplete or reordered mmio recording")
    if sha256("\n".join(text for _, text in output).encode()).hexdigest() != _STDOUT:
        raise ValueError("unreviewed mmio output")
    lines = source.splitlines()
    rows = []
    for name, site, ln in _SITES:
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"missing {name} at {site}")
        rows.append((name, site, ln, output[ln - 1][1]))
    return sorted(rows, key=lambda row: row[2])
