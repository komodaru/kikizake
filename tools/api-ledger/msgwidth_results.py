"""Message and window result widths on Windows x86."""

from hashlib import sha256


SOURCE = "bfd51c520b7a0c9edf6beb86d6d5d984d6128cc9b061ef9bd89765d3657f2712"
_TEXT = "16d8f042176c5c9207f9fb508c5df4f47a8f9c33a664612c08ecae76b125cf6d"
_RECORD = "7aad7c89325dde8c6bbbf24a8474fb20f208eb201f630ea041f77e41a1eeb7da"

# One return line per call. Exclude the callbacks and the Ptr macro
# names, which do not identify separate entry points in this x86 build.
_SITES = (
    (1, 92, "PostMessageA"),
    (2, 41, "GetMessageA"),
    (5, 46, "DispatchMessageA"),
    (9, 94, "PostThreadMessageA"),
    (10, 41, "GetMessageA"),
    (13, 98, "SendMessageA"),
    (17, 102, "SendMessageTimeoutA"),
    (22, 106, "CallWindowProcA"),
    (26, 56, "SendMessageA"),
    (30, 122, "SetTimer"),
    (32, 131, "KillTimer"),
    (35, 138, "GetWindowLongA"),
    (38, 143, "GetWindowLongA"),
    (39, 144, "GetWindowLongA"),
    (42, 149, "GetWindowLongA"),
    (45, 156, "GetClassLongA"),
    (48, 164, "GetDlgCtrlID"),
    (50, 172, "DialogBoxIndirectParamA"),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed msgwidth source")
    if [n for n, _ in output] != list(range(1, 51)):
        raise ValueError("incomplete msgwidth recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _RECORD:
        raise ValueError("changed msgwidth observations")
    lines = source.splitlines()
    rows = []
    for ln, site, name in _SITES:
        text = output[ln - 1][1]
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"unexpected msgwidth call at {site}")
        rows.append((name, site, ln, text))
    return rows
