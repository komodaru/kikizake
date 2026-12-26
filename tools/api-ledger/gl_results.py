"""Bind the published gl-32 transcript to the executed C expressions."""

import hashlib
import re


SOURCE = "6b40174483649749d2d4d3daa58a04af0edd7b9409d24636ee45f8617fba9c37"
C_SHA256 = "1bc92f1aa414119ee7775d71ab609539997c4a803e5a1c8aa3b72c2f0e74fb3f"
STDOUT_SHA256 = "9eccca68aabc365445c71489d24b8fd0982c27f4277f270a1d949ff90fa01f62"

IMAGE_SHA256 = {
    "clear": "62b7aa6053e33f6ac9d87275cbf01736b7d30e7e45281a56730b23a155a536d7",
    "raster": "9798f8056df8f1f026787aa56afe6964d81b47c8870de396c4163547391d356e",
    "textures": "72d4531ff3869efa2a83e6df8694dee839bceff92951a8caaf08f2cd7e153ca0",
    "formats": "2c5d21c8960c782424a468d76dbc0ec358b5daae675e01048fcf11dc1b742f2f",
    "blend_depth": "5e0cfa56a80fd027be3b45b7fae27065308a3eee7e7568252e7313588ccf1ef9",
    "transforms": "ba05daabfc22449443d7b4cae1965288c835b6e839f8a6db9f5bde8131ad5b13",
}

# The guards at 78 exit on either failure. The equality at 79 therefore
# compares a successfully bound context with a non-null handle.
RESULTS = {
    "current 1": ((77, "wglCreateContext"), (78, "wglMakeCurrent"), (79, "wglGetCurrentContext")),
    "viewport 0 0 64 64": ((81, "glGetIntegerv"),),
    "glCopyTexImage2D 0": ((188, "glCopyTexImage2D"), (189, "glGetError")),
    "wglSwapLayerBuffers main 1": ((253, "wglSwapLayerBuffers"),),
    "glGetError 0": ((254, "glGetError"),),
    "wglDeleteContext 1": ((256, "wglDeleteContext"),),
}

# Each image names a composite observation. shot reads the back buffer and
# prints an extra line for any GL error. Only select sites on the path to
# that shot, before reset discards state. No inference from API spellings
# in comments, setup declarations or cleanup with an unchecked return.
READBACK = ((17, "glPixelStorei"), (18, "glReadBuffer"), (19, "glReadPixels"))
SHOTS = {
    "clear": (98, 1, (
        (88, "glClearColor"), (89, "glClear"), (90, "glEnable"), (91, "glScissor"),
    )),
    "raster": (131, 2, (
        (34, "glViewport"), (35, "glMatrixMode"), (35, "glLoadIdentity"), (35, "glOrtho"),
        (103, "glBegin"), (104, "glColor3f"), (104, "glVertex2f"), (107, "glEnd"),
        (108, "glShadeModel"), (116, "glBlendFunc"), (125, "glDisable"),
    )),
    "textures": (163, 2, (
        # tex_of at 139 binds the texture consumed by quad at 143.
        (55, "glGenTextures"), (56, "glBindTexture"), (58, "glTexImage2D"),
        (59, "glTexParameteri"), (46, "glTexCoord2f"), (155, "glColor4f"), (158, "glTexEnvi"),
    )),
    "formats": (193, 4, ((184, "glTexSubImage2D"),)),
    "blend_depth": (233, 4, (
        (199, "glClearDepth"), (218, "glAlphaFunc"), (227, "glDepthFunc"), (229, "glVertex3f"),
    )),
    "transforms": (250, 2, ((244, "glTranslatef"), (245, "glRotatef"), (246, "glScalef"))),
}


def bind(source, output):
    # Pin control flow as well as call sites. SOURCE is the runner's src
    # stamp, whereas C_SHA256 covers the normalized C text alone.
    source = source.replace("\r\n", "\n")
    if hashlib.sha256(source.encode()).hexdigest() != C_SHA256:
        raise ValueError("unexpected gl.c revision")
    lines = source.splitlines()
    replies = list(output)
    if [n for n, _ in replies] != list(range(1, 15)):
        raise ValueError("missing, repeated or reordered GL output")
    text = "".join(s + "\n" for _, s in replies)
    if hashlib.sha256(text.encode()).hexdigest() != STDOUT_SHA256:
        raise ValueError("unexpected gl-32 transcript")

    sites = RESULTS.copy()
    for label, (line, tol, calls) in SHOTS.items():
        if lines[line - 1].strip() != f'shot("{label}", {tol});':
            raise ValueError(f"missing GL shot at line {line}")
        sites[f"image {label} 64 64 {tol}"] = calls + READBACK

    rows = []
    for number, reply in replies:
        # Omit the pixel format and hardware limit reports.
        if number in (1, 4):
            continue
        for line, name in sites.pop(reply):
            if not re.search(r"\b" + name + r"\(", lines[line - 1]):
                raise ValueError(f"missing {name} at line {line}")
            rows.append((name, line, number, reply))
    if sites:
        raise ValueError("missing GL observations")
    return rows


def image_path(root, result):
    # The output line identifies a composite readback, not a return code.
    label = result.split()[1]
    if label not in SHOTS:
        raise ValueError("unreviewed GL image")
    relative = f"golden/probes/gl-32/{label}.png"
    path = root / relative
    header = bytes.fromhex("89504e470d0a1a0a 0000000d 49484452 00000040 00000040")
    if not path.is_file() or not path.read_bytes().startswith(header):
        raise ValueError(f"missing or invalid 64x64 GL recording: {label}")
    if hashlib.sha256(path.read_bytes()).hexdigest() != IMAGE_SHA256[label]:
        raise ValueError(f"unreviewed GL image bytes: {label}")
    return relative
