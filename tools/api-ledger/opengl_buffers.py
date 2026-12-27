"""Reviewed OpenGL x86 GL_2D feedback and selection records."""
from hashlib import sha256
import json

# Digest of ordered input and replies, used words, return, buffer type,
# command ordinal and 1-based inclusive spans of the observed buffer.
SITES = {
    "gap-select-1": ("721a5de154d6c6b5959eed7f09310241e09f4a1739bc32f58c97cf5eebfbd6ce", 21, 21, "f", (
        ("glPassThrough", 9, "gl glPassThrough 3.5", 1, "1792 3.5"),
        ("glDrawPixels", 26, "gldraw 1 1 0x1908 0x1401 1 4", 19, "1797 3.00390625 3.00390625"),
    )),
    "gap-select-8": ("bb196da7f30e98da7da57578d9e516c9be33ec505aa30176854ff5eac9ce0f6d", 23, 23, "f", (
        ("glDrawArrays", 12, "gl glDrawArrays 4 0 3", 3,
         "1795 3 2.00390625 2.00390625 12.9960938 4 6 12.9960938"),
    )),
    "gap-select-10": ("ffacbe095154e15dee860159ea8e02c8dab3d17c97e2cd928bf4fc59cdcb4129", 18, 18, "f", (
        ("glEvalMesh1", 12, "gl glEvalMesh1 0x1b00 0 4", 1,
         "1793 2.00390625 2.00390625 1793 2.1875 2.34375 1793 2.37109375 2.6796875 "
         "1793 2.546875 3.0078125 1793 2.72265625 3.3359375"),
        ("glEvalCoord1f", 15, "gl glEvalCoord1f 0.5", 16, "1793 2.37109375 2.6796875"),
    )),
    "gap-select-6": ("445f2b33a27debe0b8ab79105a74c2d093050c2b9ce7b24d26774fbf31f5b22f", 8, 2, "u", (
        ("glPushName", 12, "gl glPushName 7", 1, "1 2147482496 2147482496 7"),
        ("glLoadName", 14, "gl glLoadName 8", 5, "1 2147482496 2147482496 8"),
    )),
    "gap-select-7": ("38e5de220af585e7893efe29f7a0d1f11641b4eb6a232dfa3625734026a43750", 10, 2, "u", (
        ("glCallList", 21, "gl glCallList 2", 1, "2 2147482496 2147482496 7 9"),
    )),
}


def bind(case, lines, output):
    if case not in SITES:
        return []
    digest, used, count, kind, sites = SITES[case]
    for seq in (lines, output):
        if any(n <= 0 for n, _ in seq) or any(x[0] >= y[0] for x, y in zip(seq, seq[1:])):
            raise ValueError(case)
    contents = [[v for _, v in seq] for seq in (lines, output)]
    if sha256(json.dumps(contents, separators=(",", ":")).encode()).hexdigest() != digest:
        raise ValueError(f"unreviewed input or reply in {case}")
    cmds, replies = contents
    ln, reply = output[3]
    label, *words = reply.split()
    sentinel = {"f": "-107374176", "u": "3435973836"}[kind]
    if (replies != ["glctx ok 1", "ret 0", f"ret {count}", reply, "glerr 0"]
            or cmds[-2] != f"globuf {kind} {len(words)}" or label != "obuf"
            or len(words) <= used or any(v != sentinel for v in words[used:])):
        raise ValueError(case)
    rows = []
    for name, i, expected, start, span in sites:
        cmd, actual = lines[i-1]
        api = "glDrawPixels" if actual.startswith("gldraw ") else actual.split()[1]
        end = start - 1 + len(span.split())
        if (api != name or actual != expected or not 1 <= start <= end <= used
                or words[start-1:end] != span.split()):
            raise ValueError(name)
        rows.append((name, cmd, ln, reply))
    return rows
