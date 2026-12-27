"""Successful size queries for fixed WMV and WMA codec metadata."""

from hashlib import sha256


SOURCE = "f99c916b32e58f4fd84d10a9df4b4570a60b60b03f7833acfeb34550a1669f1a"
_C = "2707e4ea01ddd018424b35927250a2fdee8a967c1798b9c44b39eda7c8dda59e"


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mfwmv source")
    if [ln for ln, _ in output] != list(range(1, 28)):
        raise ValueError("incomplete or reordered mfwmv transcript")
    # The audio getter prints "- " before the size on failure. Only the
    # native stream, not the later float conversion, returned an actual blob.
    rows = []
    for name, site, number, expected in (
        ("IMFMediaType_GetBlobSize", 148, 7, "  codec data: 0 4 bytes"),
        ("IMFMediaType_GetAllocatedBlob", 141, 9,
         "  handler's: audio subtype 0x161 2 ch 44100 Hz 16 bits align 371 avg 8000, user data 10"),
    ):
        ln, text = output[number - 1]
        if text != expected or name + "(t, &MF_MT_USER_DATA," not in source.splitlines()[site - 1]:
            raise ValueError(f"unexpected mfwmv metadata at {ln}")
        rows.append((name, site, ln, text))
    return rows
