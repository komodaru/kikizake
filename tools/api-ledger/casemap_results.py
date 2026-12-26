"""Only the explicit x86 BMP casing rows carry per-character results."""

from hashlib import sha256
import re


SOURCE = "abf759f659148a6031f74f85f54fe70131504a68aadd5e687b4abf7ad7e4a107"
_C = "7b84056a1bc2e3426388f96136e95fe84c94da449ca3a2432bdac47cb37dbd16"
_ROW = re.compile(r"([0-9a-f]{4}) up ([0-9a-f]{4}) lo ([0-9a-f]{4}) lcmap up ([0-9a-f]{4}) lo ([0-9a-f]{4})")


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed casemap source")
    if [ln for ln, _ in output] != list(range(1, 1948)) or output[-1][1] != "changed 1946":
        raise ValueError("incomplete or reordered casemap output")
    rows = []
    last = 0
    for ln, text in output[:-1]:
        match = _ROW.fullmatch(text)
        if not match:
            raise ValueError(f"invalid casemap row {ln}")
        c, upper, lower, mapped_up, mapped_lo = (int(x, 16) for x in match.groups())
        # Zero is the probe's replacement if LCMapStringW did not return 1.
        if c <= last or not mapped_up or not mapped_lo or c == upper == lower == mapped_up == mapped_lo:
            raise ValueError(f"unexpected casemap result at {ln}")
        last = c
        rows.extend((name, site, ln, text) for name, site in (
            ("CharUpperBuffW", 11), ("CharLowerBuffW", 12), ("LCMapStringW", 14), ("LCMapStringW", 15),
        ))
    return rows
