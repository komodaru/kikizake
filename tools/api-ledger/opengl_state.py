"""Changed OpenGL state in x86 set-* and matrix-* recordings."""

from hashlib import sha256


# One-based command ordinals: setter, previous query (0 for defaults),
# query after the setter, error check. Distinct pnames on adjacent queries
# matter, e.g. the point size is b11 and the line width is b21.
SITES = {
    "set-blendfunc": (("glBlendFunc", 6, 4, 8, 9),),
    "set-enums": (
        ("glDepthFunc", 11, 3, 12, 13),
        ("glAlphaFunc", 14, 6, 15, 16),
        ("glStencilFunc", 17, 9, 18, 19),
        ("glLogicOp", 95, 93, 96, 97),
        ("glStencilOp", 149, 146, 151, 152),
        ("glShadeModel", 185, 184, 186, 203),
        ("glMatrixMode", 189, 188, 190, 203),
        ("glHint", 193, 0, 194, 203),
    ),
    "set-values-0": (
        ("glPixelStorei", 2, 0, 3, 5),
        ("glColorMask", 13, 7, 14, 16),
    ),
    "set-values-5": (("glScissor", 13, 11, 15, 16),),
    "set-values-9": (("glDepthRange", 19, 3, 20, 21),),
    "set-values-11": (("glPointSize", 10, 4, 12, 13),),
    "set-values-12": (("glLineWidth", 10, 7, 11, 13),),
    "set-values-18": (("glViewport", 18, 15, 19, 21),),
    "set-values-19": (("glClearDepth", 2, 0, 3, 4),),
    "set-values-21": (
        ("glColor4f", 13, 11, 14, 15),
        ("glClearColor", 19, 3, 20, 21),
    ),
    "matrix-stack-1701": (
        ("glPushMatrix", 8, 5, 9, 10),
        ("glPopMatrix", 143, 141, 144, 145),
    ),
    "matrix-1": (("glTranslatef", 3, 0, 4, 6),),
    "matrix-3": (("glRotatef", 3, 0, 4, 6),),
    "matrix-5": (("glScalef", 3, 0, 4, 6),),
    "matrix-9": (("glOrtho", 3, 0, 4, 6),),
    "matrix-21": (("glFrustum", 4, 0, 5, 7),),
}

# Same 32-bit color context as defaults-i-32 / defaults-f-32. MatrixMode
# selects the queried stack. In matrix-21 glLoadIdentity also precedes Frustum.
_IDENTITY = " ".join("3f800000" if n % 5 == 0 else "00000000" for n in range(16))
DEFAULTS = {
    "glget i 0xc50 1": "4352",
    "glget i 0xcf1 1": "0",
    "glget f 0xb73 1": "3f800000",
    "glget f 0xba6 16": _IDENTITY,
    "glget f 0xba7 16": _IDENTITY,
    "glget f 0xba8 16": _IDENTITY,
}

# Pin the ordered commands together with their full x86 transcript.
_PINS = {
    "set-blendfunc": "8f9edb1fde42180551420a332ad325fd58b2ff3f4cbf612f87569d362e9a9fcb",
    "set-enums": "5b44941001ffe3c6daf309da141915a3ed7ae0f3a25379bcebe704bb36b99bb1",
    "set-values-0": "4837c95869abf6cc6f37d8737f59aa873d2d633c3db4b8b90b030bc3b4726e0d",
    "set-values-5": "3ba138119d8e894bba0dd4f8293d377b07ebaa4ef0b41bc63af8a286c63a6d76",
    "set-values-9": "72286c9f50a22e24c83c755a5eff44d078cdbcc7df264b673ad3cb22e38141e7",
    "set-values-11": "8b963fc5114ea20e34cc415055023ffe0c67efaff1cdb92cb4c4b18e05698a0f",
    "set-values-12": "3d932d6e0adb7f5df62b8012680b079210ba029add51509c69fd924e97f1053f",
    "set-values-18": "943a3f7c8433b62af5a8d94777888da382b7c428343230cded6cdfcd1b8a9734",
    "set-values-19": "c30c3aeb8eeed5b1d7011a6018d88b8fd4432ed41a8f2e1eaf2eba1a52931352",
    "set-values-21": "0d5aae6287902e070f2024b904f19092a24f31db946cdcd3cec23c511b4abdd2",
    "matrix-stack-1701": "a60cb8d51d4504781173d14322a9f8af479fad3ea9d66e4e23b095aace0aa418",
    "matrix-1": "f871cbdf89019be864800ca5dd1b7d0ce8b4e6cf1a37287229abb8ffa4c286f3",
    "matrix-3": "ebe7e58328d9213501291e2bd6a9fd7ccdb01c8db20b621c19c083b2e054fa46",
    "matrix-5": "0185d8cc98544a071ee47c9483aaa4a3bfaf1a6253e5781e18ce3b08696e312e",
    "matrix-9": "68271dca615c5e2a4569e6d9c1c129cc7ce53fdb9f7b34ae90af5ebc0724fc72",
    "matrix-21": "bd67690fd56f72d1e05ab1bd5eb05755c8f5dbec25e8a6216e215eadd35fceac",
}


def bind(case, lines, output):
    if case not in SITES:
        return []
    for records in (lines, output):
        if any(a[0] >= b[0] for a, b in zip(records, records[1:])):
            raise ValueError(f"unordered OpenGL records: {case}")
    text = "\n".join(c for _, c in lines) + "\0" + "\n".join(t for _, t in output)
    if sha256(text.encode()).hexdigest() != _PINS[case]:
        raise ValueError(f"unreviewed OpenGL state recording: {case}")
    commands = dict(enumerate((c for _, c in lines), 1))
    emitting = [i for i, c in commands.items() if not c.startswith("gl ")]
    replies = dict(zip(emitting, output, strict=True))
    rows = []
    for name, setter, previous, query, check in SITES[case]:
        if commands[setter].split()[:2] != ["gl", name] or not previous < setter < query < check:
            raise ValueError(f"unexpected setter for {name}")
        if commands[check] != "glerr" or replies[check][1] != "glerr 0":
            raise ValueError(f"error after {name}")
        op, _, pname, size = commands[query].split()
        ln, reply = replies[query]
        prefix = "get " + pname.removeprefix("0x") + " = "
        if op != "glget" or not reply.startswith(prefix) or len(reply[len(prefix):].split()) != int(size):
            raise ValueError(f"unexpected query for {name}")
        if previous:
            if commands[previous] != commands[query]:
                raise ValueError(f"different baseline query for {name}")
            before = replies[previous][1]
        else:
            before = prefix + DEFAULTS[commands[query]]
        if not before.startswith(prefix) or before == reply:
            raise ValueError(f"no observed state change for {name}")
        rows.append((name, lines[setter - 1][0], ln, reply))
    return rows
