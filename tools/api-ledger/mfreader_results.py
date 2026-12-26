"""New audio reader results in the x86 MF file and byte-stream recordings."""

from hashlib import sha256


SOURCE = "30dda7d9e78d6a0a1288b3ccbb1ace0be0000e63f2d876b5d5db94e89cdb1e49"
_C = "6e0d39b8ef9a0b49b1a6a0ce5dc89bd7f5a3a9b16cccaf3e8458575e23a7233b"


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mfreader source")
    if [ln for ln, _ in output] != list(range(1, 80)):
        raise ValueError("incomplete or reordered mfreader transcript")
    rows = []
    lines = source.splitlines()

    def add(number, expected, name, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected mfreader reply at {ln}")
        for site in sites:
            if name + "(" not in lines[site - 1]:
                raise ValueError(f"missing {name} at mfreader.c:{site}")
            rows.append((name, site, ln, text))

    for start, label in ((3, "m4a"), (22, "mp3"), (41, "wav"), (59, "mp3 stream")):
        # The OR of the two selection HRESULTs is zero only if both are zero.
        # The separate stream-5 call in printf also receives &sel, so do not
        # attribute the printed flag to either GetStreamSelection call.
        add(start, f"{label}: select 0, selected 1; stream 5 0xc00d36b3", "IMFSourceReader_SetStreamSelection", 104, 105)
        if label.startswith("mp3"):
            add(start + 2, "  native: audio 1 subtype 0x55 compressed 1 ch 2 rate 44100 bits - align 1 independent -",
                "IMFMediaType_IsCompressedFormat", 51)
        wave = "1 rate 22050 avg 44100 align 2" if label == "wav" else "2 rate 44100 avg 176400 align 4"
        add(start + 7, f"  wave: size 18 tag 0x1 ch {wave} bits 16 extra 0", "MFCreateWaveFormatExFromMFMediaType", 135)
        add(start + 8, "  end of stream: flags 0x2 sample 0", "IMFSourceReader_ReadSample", 70)
    add(58, "mp3 from a byte stream: 0", "MFCreateSourceReaderFromByteStream", 307)
    return sorted(rows, key=lambda row: row[2])
