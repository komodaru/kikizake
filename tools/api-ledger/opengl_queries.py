"""OpenGL x86 state changes with a subsequent query and an error check."""

from hashlib import sha256
import json


# One-based setter and query command numbers, reply and glerr output numbers.
# Pin ordered contents within each case, independent of preceding cases.
SITES = {
    "set-values-20": ("d8f00d25ed0dc2fecc5567035e1e4a4512c225fcc5146aeac386f6778086f3dd", (
        ("glStencilMask", 21, 23, 15, 17,
         "gl glStencilMask 0xffffffff", "glget i 0xb98 1", "get b98 = 255"),
        ("glClearStencil", 22, 24, 16, 17,
         "gl glClearStencil 0xffffffff", "glget i 0xb91 1", "get b91 = 255"),
    )),
    "other-calls-3": ("627f60e9e78e60eef1bd4081398a63109913c2804629ec0831a489ea90486aac", (
        ("glNormal3f", 8, 9, 2, 6,
         "gl glNormal3f 0.25 -0.5 2", "glget f 0xb02 3", "get b02 = 3e800000 bf000000 40000000"),
        ("glPixelStoref", 26, 28, 7, 6,
         "gl glPixelStoref 0xcf2 3.4", "glget i 0xcf2 1", "get cf2 = 3"),
    )),
    "line-stipple-0": ("3b62068903b597cf3877f5ad6bdce59f13b5def7b431fc063fe8e522953d9b2b", (
        ("glLineStipple", 10, 11, 5, 7,
         "gl glLineStipple 300 74565", "glget i 0xb25 1", "get b25 = 9029"),
    )),
    "array-more-outside": ("f90c76f01099159c2bbaa30684acf95be757e5ae279f85acb0f6c43ec0a72e05", (
        ("glArrayElement", 14, 16, 4, 5,
         "gl glArrayElement 2", "glget f 0xb00 4", "get b00 = 00000000 00000000 3f800000 3f800000"),
    )),
    "gap-forms-1": ("bc2af5f6e4dae08edfb9c842545fabc8224daca7fb0c19fc49d41844b9a73fb4", (
        ("glFogi", 39, 42, 5, 9,
         "gl glFogi 0xb65 0x2601", "glget i 0xb65 1", "get b65 = 9729"),
    )),
    "gap-list-0": ("f61b0b4a9154764f63e89db2f06329a804f83c69a5cec434cd81454f16295756", (
        ("glListBase", 24, 26, 9, 10,
         "gl glListBase 1", "glget i 0xb32 1", "get b32 = 1"),
    )),
    "gap-eval-0": ("95b23830e8f34edf9005e04a26b29a4a14a7aa0c20101055702f7fcee6ae0d50", (
        ("glMap1f", 7, 25, 4, 9,
         "glp glMap1f iffii 0xd97 0 1 3 3 f 1 1 0 8 15 0 15 1 0", "glq glGetMapfv ii 0xd97 0xa00 f 9", "q 1 1 0 8 15 0 15 1 0"),
        ("glMapGrid1f", 20, 29, 8, 9,
         "gl glMapGrid1f 8 0 1", "glget i 0xdd1 1", "get dd1 = 8"),
        ("glMap2f", 35, 44, 14, 15,
         "glp glMap2f iffiiffii 0xdb7 0 1 3 2 0 1 6 2 f 1 1 0 14 1 0 1 14 0 14 14 0", "glq glGetMapiv ii 0xdb7 0xa01 i 2", "q 2 2"),
    )),
    "tex-open-gen-0": ("53d6379b63c80cdea07f45bdd3432b4a2ee6059eb3c7765304ae29dc42ad1eb9", (
        ("glTexGeni", 11, 33, 3, 6,
         "gl glTexGeni 8192 9472 9217", "gltexq gen 8192 9472 i 1", "texq 9217"),
    )),
    "attrib-more-color-pushed-line": ("650256ad325aca6a0cb1c5a0e899c29eb6a58b18dc2b28c845f54e1a5362fbdd", (
        ("glClearIndex", 10, 13, 2, 4,
         "gl glClearIndex 6", "glget f 0xc20 1", "get c20 = 40c00000"),
        ("glIndexMask", 11, 14, 3, 4,
         "gl glIndexMask 9", "glget i 0xc21 1", "get c21 = 9"),
    )),
    "attrib-more-pixel-pushed-line": ("a342a841ed408fada5c12cef969f764f7f90ba94248bea1713499f5afc61b085", (
        ("glPixelZoom", 11, 15, 2, 6,
         "gl glPixelZoom 4 5", "glget f 0xd16 1", "get d16 = 40800000"),
        ("glPixelTransferi", 12, 17, 4, 6,
         "gl glPixelTransferi 0xd12 3", "glget i 0xd12 1", "get d12 = 3"),
        ("glPixelTransferf", 13, 18, 5, 6,
         "gl glPixelTransferf 0xd1e 0.25", "glget f 0xd1e 1", "get d1e = 3e800000"),
    )),
    "attrib-more-current-pushed-line": ("27f4f3b58f0e16ae2bede3c263c3e7a95809c325d1ec7de1a16d9cf0a53c931f", (
        ("glTexCoord4f", 11, 16, 2, 8,
         "gl glTexCoord4f 0.5 0.625 0.75 0.875", "glget f 0xb03 4", "get b03 = 3f000000 3f200000 3f400000 3f600000"),
        ("glRasterPos2f", 13, 17, 3, 8,
         "gl glRasterPos2f 7 9", "glget f 0xb07 4", "get b07 = 40e00000 410ff000 3f000000 3f800000"),
        ("glColor4ub", 12, 19, 5, 8,
         "gl glColor4ub 10 20 30 40", "glget f 0xb04 4", "get b04 = 3d20a0a1 3da0a0a1 3df0f0f2 3e20a0a1"),
    )),
    "array-more-client-stack": ("228b0d9b97d378cf2d53e600a76775636fb3ae40943732e4215db2fda2b93008", (
        ("glEnableClientState", 31, 34, 9, 13,
         "gl glEnableClientState 0x8076", "glisen 0x8076", "isen 8076 = 1"),
    )),
    "poly-offset-0": ("2bef9bd47ce82ee1469b9d6d8cfc0b3f837d571827824935906e94f17c9c035c", (
        ("glPolygonOffset", 111, 121, 13, 16,
         "gl glPolygonOffset 0 7.25", "glget f 0x2a00 1", "get 2a00 = 40e80000"),
    )),
    "fog-rects-0": ("25daa3c34a70a46ec9fc48523f43ae85a81d8d05a4eb897bbe2fa2475800095a", (
        ("glFogf", 250, 366, 6, 10,
         "gl glFogf 0xb62 1.151", "glget f 0xb62 1", "get b62 = 3f9353f8"),
        ("glFogfv", 381, 382, 16, 18,
         "glfogv 0xb66 2 -1 0.5 0.25", "glget f 0xb66 4", "get b66 = 3f800000 00000000 3f000000 3e800000"),
    )),
}


def bind(case, lines, output):
    if case not in SITES:
        return []
    digest, sites = SITES[case]
    for seq in (lines, output):
        if any(n <= 0 for n, _ in seq) or any(x[0] >= y[0] for x, y in zip(seq, seq[1:])):
            raise ValueError(f"unordered lines in {case}")
    contents = [[v for _, v in seq] for seq in (lines, output)]
    raw = json.dumps(contents, separators=(",", ":")).encode()
    if sha256(raw).hexdigest() != digest:
        raise ValueError(f"unreviewed input or reply in {case}")
    rows = []
    for name, i, q, r, e, setter, query, expected in sites:
        cmd, actual = lines[i - 1]
        ln, reply = output[r - 1]
        op = "glFogfv" if actual.startswith("glfogv ") else actual.split()[1]
        if (i >= q or op != name or actual != setter or lines[q - 1][1] != query
                or reply != expected or output[e - 1][1] != "glerr 0"
                or not output[0][1].startswith("glctx ok ")):
            raise ValueError(f"invalid site for {name}")
        rows.append((name, cmd, ln, reply))
    return rows
