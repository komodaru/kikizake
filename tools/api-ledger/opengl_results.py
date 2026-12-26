"""Direct x86 case results from runner/opengl.c, independent of the GL image probe."""

from hashlib import sha256


# One reviewed example per entry point. Each block pins the complete ordered
# commands (including setup), the output count and the two 1-based ordinals
# within windows.cases. No machine strings, font observations or generated
# object names. The DC is an equality flag and the pointer query a slot index.
# Name, command index, command, reply index, exact reply.
SITES = {
    "gap-forms-0": ("b15243808f05f254c1ad7e11dee0761a769caaf36ec635925e110a7194d398c6", 110, ()),
    "ctx-8": ("3070f40ac4120c445325272008f59bf250e6e1113b1d8e3ed274734b8ec27127", 12, (
        ("wglGetCurrentDC", 3, "glcur", 3, "glcur 1 1"),
        ("glGetString", 8, "glstr 0", 8, "str 0 = (null)"),
    )),
    "ctx-pf-3": ("b9a770dd690ba2c041309c7a2be191ce3283383672f2974be78351f269621b91", 6, (
        ("SetPixelFormat", 1, "glctx 32 3", 1, "glctx set failed 87"),
    )),
    "ctx-pf-1": ("1f24b883b1b4170a48a0ece4381c89928db24c964410253a23ea46c051680bbc", 6, (
        ("glGetBooleanv", 6, "glget b 0xc32 1", 6, "get c32 = 0"),
    )),
    "defaults-f-32": ("c91569610881ba6aa2f74ce660ce3827063498b5f251ed5ba51ba0608e2aebbe", 230, (
        ("glGetFloatv", 2, "glget f 0xb00 16 # CURRENT_COLOR", 2, "get b00 =" + " 3f800000" * 4 + " -" * 12),
    )),
    "defaults-d-32": ("d0836c8614c0d264ecd211fafc5b2c8f2bcbfa084b8d9b240dfddd704aabe7e3", 230, (
        ("glGetDoublev", 2, "glget d 0xb00 16 # CURRENT_COLOR", 2, "get b00 =" + " 3ff0000000000000" * 4 + " -" * 12),
    )),
    "defaults-caps": ("61aa4b731c156bee09f6fa1407b5ebab6d0b7e4f8264b1d54482b1df6cefee6f", 68, (
        ("glIsEnabled", 2, "glisen 0xb10", 2, "isen b10 = 0"),
    )),
    "tex-open-0": ("ced44b346c7ec67e8ca72948d2234d30351c2675d7adc6cd92758792d5b07b50", 20, (
        ("glIsTexture", 8, "glistex 1", 3, "istex 0"),
        ("glGetTexParameteriv", 12, "gltexq param 3553 10240 i 1", 6, "texq 9729"),
        ("glGetTexParameterfv", 18, "gltexq param 3553 4100 f 4", 12, "texq 0 0 0 0"),
        ("glAreTexturesResident", 19, "glresident 1 2 3", 13, "resident 0 0 90 90"),
    )),
    "tex-open-format-0": ("22388090f63942475acbbcda4bd41b327d6cdfb9bc999a0851725ce5caaec7b5", 15, (
        ("glGetTexLevelParameteriv", 9, "gltexq level 3553 0 4096 i 1", 3, "texq 4"),
        ("glGetTexImage", 19, "glteximg 3553 0 0x1908 0x1401 32", 13, "read 100000fff50000ffcf0000ff730000ff670000ff680000ffd10000ffa30000ff"),
    )),
    "tex-open-env-0": ("1e09127a091688a1a9d44a19812120f983e77d9b1fffa84cf09ca42305ed6959", 5, (
        ("glGetTexEnviv", 28, "gltexq env 8960 8704 i 1", 2, "texq 8448"),
        ("glGetTexEnvfv", 29, "gltexq env 8960 8705 f 4", 3, "texq 0.25 0.5 0.75000006 0.5"),
    )),
    "tex-open-gen-0": ("fe4ec8955dc3e0a745b5b0a107eefc5eaa7a243a26052cd7d3fb8e1e6e05b845", 6, (
        ("glGetTexGeniv", 33, "gltexq gen 8192 9472 i 1", 3, "texq 9217"),
        ("glGetTexGenfv", 34, "gltexq gen 8192 9473 f 4", 4, "texq 0.0625 0 0 0.100000001"),
        ("glGetTexGendv", 35, "gltexq gen 8193 9474 d 4", 5, "texq 0 0.125 0 0.25"),
    )),
    "gap-list-0": ("66b4355f017c0da3c06c3fb0b5cf212d7746b1df910c04a3e82ffcb07db3b5c9", 19, (
        ("glIsList", 8, "glr glIsList b i 1", 3, "ret 1"),
    )),
    "gap-array-0": ("daf8a9846485ecbf649436643ba521dc81bbf5073444e52e98a514d6d766568a", 12, (
        ("glGetPointerv", 21, "glq glGetPointerv i 0x808e p 1", 5, "q 1"),
    )),
    "gap-eval-0": ("450126e7190a2b2c3b4cdd4f295507010dc1c14ea152cb0a1ce48ff8eae541ff", 15, (
        ("glGetMapfv", 25, "glq glGetMapfv ii 0xd97 0xa00 f 9", 4, "q 1 1 0 8 15 0 15 1 0"),
        ("glGetMapiv", 26, "glq glGetMapiv ii 0xd97 0xa01 i 1", 5, "q 3"),
        ("glGetMapdv", 27, "glq glGetMapdv ii 0xd97 0xa02 d 2", 6, "q 0 1"),
    )),
    "gap-select-0": ("27501f06fb021931fb9fa09674ed0b6a3e16def7d4c1303ae537d9dcf8027f6a", 12, (
        ("glRenderMode", 27, "glr glRenderMode i i 0x1c00", 4, "ret 2"),
    )),
    "gap-light-0": ("4b40077468cd91584ce0b08c1f2988832776da7c82d002b092f089b78d0ebc8f", 24, (
        ("glGetLightfv", 7, "glq glGetLightfv ii 0x4001 0x1201 f 4", 2, "q 0 0 0 1"),
        ("glGetLightiv", 9, "glq glGetLightiv ii 0x4000 0x1206 i 1", 4, "q 180"),
        ("glGetMaterialfv", 10, "glq glGetMaterialfv ii 0x404 0x1601 f 1", 5, "q 0"),
        ("glGetMaterialiv", 39, "glq glGetMaterialiv ii 0x404 0x1201 i 4", 18, "q 1717986048 1288489600 858993024 2147482496"),
    )),
    "gap-clip-0": ("2cc52617fbfe908d63fc312593f0d534a9b3b88e295e6b8019d591c0192ca5db", 5, (
        ("glGetClipPlane", 10, "glq glGetClipPlane i 0x3000 d 4", 2, "q 1 -1 0 -2"),
    )),
    "gap-stipple-0": ("cfb2dfc4b446d4c7753b32749ebbf41efeb36077cc6c02b386caac901a432cb3", 7, (
        ("glGetPolygonStipple", 7, "glq glGetPolygonStipple - ub 128", 2, "q" + " 255" * 128),
    )),
    "gap-pixelmap-0": ("4b5035fd264fe468d75e7f5a44e52274bcdb618ec80b15650ccfb3cd678967e7", 13, (
        ("glGetPixelMapfv", 18, "glq glGetPixelMapfv i 0xc76 f 4", 6, "q 0 0.25 0.5 1"),
        ("glGetPixelMapuiv", 19, "glq glGetPixelMapuiv i 0xc77 ui 2", 7, "q 0 4294967040"),
        ("glGetPixelMapusv", 20, "glq glGetPixelMapusv i 0xc78 us 3", 8, "q 65535 0 32768"),
    )),
    "gap-wgl-0": ("1206a367995836b1300cb2ff9b92d783194b1574df665f18373c50e86b563b8a", 29, (
        ("wglSwapMultipleBuffers", 14, "wglx swapmultiple 1", 10, "wglx swapmultiple 1 0"),
        ("wglGetProcAddress", 15, "wglx proc glAddSwapHintRectWIN", 11, "wglx proc 1"),
        ("wglDescribeLayerPlane", 20, "wglx layer 1 1", 16, "wglx layer 0 87"),
        ("wglGetLayerPaletteEntries", 22, "wglx getlayerpal 1 0 4", 18, "wglx getlayerpal 0 87"),
        ("wglSetLayerPaletteEntries", 23, "wglx setlayerpal 1 0 4", 19, "wglx setlayerpal 0 87"),
        ("wglRealizeLayerPalette", 24, "wglx realize 1 1", 20, "wglx realize 0 87"),
        ("wglCreateLayerContext", 26, "wglx layerctx 0", 22, "wglx layerctx 1 0"),
        ("wglShareLists", 27, "wglx share", 23, "wglx share 1 0"),
        ("wglCopyContext", 28, "wglx copy 0x40000", 24, "wglx copy 1 0"),
    )),
}


# gap-forms-0 reads each current attribute immediately after setting it.
# Compare the first value of each kind with defaults-f-32 and later ones
# with the preceding float read of that kind. An unchanged reply cannot
# distinguish the call from a no-op. Integer and validity reads consume
# one line each but are not separate evidence for the setter.
_DEFAULTS = {
    "b00": ("glColor", "3f800000 3f800000 3f800000 3f800000"),
    "b01": ("glIndex", "3f800000"),
    "b02": ("glNormal", "00000000 00000000 3f800000"),
    "b03": ("glTexCoord", "00000000 00000000 00000000 3f800000"),
    "b07": ("glRasterPos", "00000000 00000000 00000000 3f800000"),
}


def current_values(lines, output):
    text = "\n".join(reply for _, reply in output)
    if sha256(text.encode()).hexdigest() != "e49a93604e18ce5a684d9e168ed9e1d3f57b06ffb2d794f813a43515dc9657ea":
        raise ValueError("unreviewed OpenGL state recording")
    previous = {key: value for key, (_, value) in _DEFAULTS.items()}
    rows = []
    replies = iter(output[1:-1])  # glctx ok 1 ... glerr 0
    for (cmd, setter), (_, query) in zip(lines, lines[1:]):
        if not query.startswith("glget "):
            continue
        ln, reply = next(replies)
        _, kind, pname, size = query.split()
        key = pname.removeprefix("0x")
        label, values = reply.split(" = ")
        if label != f"get {key}" or len(values.split()) != int(size):
            raise ValueError(f"unmatched state query at {ln}")
        if kind != "f":
            continue
        op, name, *_ = setter.split()
        if op not in ("gl", "glp") or not name.startswith(_DEFAULTS[key][0]):
            raise ValueError(f"wrong state setter at {cmd}")
        if values != previous[key]:
            rows.append((name, cmd, ln, reply))
        previous[key] = values
    if next(replies, None) is not None:
        raise ValueError("unattributed state query")
    return rows


def bind(case, lines, output):
    if case not in SITES:
        return []
    digest, count, sites = SITES[case]
    text = "\n".join(command for _, command in lines)
    if sha256(text.encode()).hexdigest() != digest or len(output) != count:
        raise ValueError(f"unexpected OpenGL case or result count: {case}")
    for records in (lines, output):
        if any(a[0] >= b[0] for a, b in zip(records, records[1:])):
            raise ValueError(f"unordered OpenGL records: {case}")
    if case == "gap-forms-0":
        return current_values(lines, output)
    rows = []
    for name, i, command, j, reply in sites:
        cmd, actual = lines[i - 1]
        ln, result = output[j - 1]
        if actual != command or result != reply:
            raise ValueError(f"unexpected OpenGL observation for {name} in {case}")
        rows.append((name, cmd, ln, result))
    return rows
