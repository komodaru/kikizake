"""Japanese CompareStringW results, grouped by the probe's two tables."""

from hashlib import sha256
from itertools import product
import re


SOURCE = "b31abfd4c51121dece456f290a39bbe041ad85fcba82a424376e4fe36c3e12d8"
_C = "ac614300f99659aa9b5eb7b0852349b2cf74577728a689681b74303cd342737b"
_ONE = "0061 0041 0065 0045 00e8 00c8 00e9 00c9 ff45 ff25 007a 005a 017e 017d ff5a ff3a 03ba 039a 3042 30a2 ff71 304b 304c 30ab 30ac ff76 3041 30a1 ff67 30fc 0031 ff11 002d 0027 005f 0020 3000 002e".split()
_TWO = "0061 0041 ff21 00e9 00c9 03ba 039a 30a2 ff71 3042 30cb ff86".split()


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed collate source")
    if [ln for ln, _ in output] != list(range(1, 365)):
        raise ValueError("incomplete or reordered collate output")
    offset = 0
    rows = []
    for name, inputs in (("one", _ONE), ("two", [" ".join(pair) for pair in product(_TWO, repeat=2)])):
        n = len(inputs)
        for i, value in enumerate(inputs):
            if output[offset + i][1] != f"{name} str {i}: {value}":
                raise ValueError(f"unexpected collate input {name} {i}")
        # Every cell is CompareStringW minus one, in the eight flags' order.
        cells = re.compile(r"(?: [012]{8}){" + str(n) + "}")
        for i in range(n):
            ln, text = output[offset + n + i]
            prefix = f"{name} row {i}:"
            if not text.startswith(prefix) or not cells.fullmatch(text[len(prefix):]):
                raise ValueError(f"invalid collate row {ln}")
            rows.append(("CompareStringW", 25, ln, text))
        offset += 2 * n
    return rows
