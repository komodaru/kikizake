"""Observable DC state, paint rectangles and scrolling in dce-32."""

from hashlib import sha256


SOURCE = "7bb87e09bdee78d6b5f654d02cc1cbf60ed9ebc17fc6c9bbe2458cc741661a8c"
_TEXT = "c571e06139d7745a4664c158025f0ae29124955575f470c52556ce3260be012e"
_RECORD = "18377cc25ba6721c3b933afc23e1cbf8bcf6dfa43cb9f480645d21ac41b65b5b"

# Recording line, then the C sites whose results are printed or compared.
# For clipbox cite its distinct invocations, preserving the DC and window.
SITES = {
    1: ((52, "GetROP2"), (52, "WindowFromDC")),
    2: ((53, "ReleaseDC"),),
    4: ((59, "GetDC"), (60, "GetROP2")),
    7: ((85, "GetDCEx"), (86, "GetClipBox")),
    8: ((87, "GetRgnBox"), (89, "GetRgnBox")),
    9: ((94, "ReleaseDC"), (95, "ReleaseDC"), (96, "WindowFromDC"),
        (97, "GetDC"), (98, "GetROP2"), (99, "ReleaseDC")),
    10: ((103, "GetDCEx"), (105, "GetClipBox")),
    11: ((106, "GetDCEx"), (107, "GetClipBox")),
    12: ((108, "GetRgnBox"), (110, "GetRgnBox")),
    13: ((109, "GetDCEx"), (111, "GetClipBox")),
    14: ((115, "GetDC"), (117, "GetDC"), (118, "GetROP2"), (118, "WindowFromDC")),
    15: ((120, "WindowFromDC"),),
    16: ((128, "GetClipBox"),),
    17: ((127, "BeginPaint"),),
    19: ((136, "GetClipBox"),),
    20: ((134, "BeginPaint"), (137, "GetDC")),
    21: ((139, "GetClipBox"),),
    22: ((141, "GetUpdateRect"),),
    23: ((146, "GetClipBox"), (148, "GetClientRect"), (149, "EqualRect"),
         (150, "SetPixel"), (153, "GetPixel")),
    24: ((160, "ScrollWindowEx"), (161, "IsRectEmpty")),
    25: ((163, "GetClipBox"),),
}


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed dce source")
    if [n for n, _ in output] != list(range(1, 29)):
        raise ValueError("incomplete dce recording")
    if sha256("\n".join(t for _, t in output[:25]).encode()).hexdigest() != _RECORD:
        raise ValueError("changed dce observations")
    lines = source.splitlines()
    rows = []
    for ln, sites in SITES.items():
        for site, api in sites:
            call = lines[site - 1].strip()
            if api == "GetClipBox" and call.startswith("clipbox("):
                call = lines[18]
            if api == "EqualRect" and "same(" in call:
                call = lines[13]
            if api + "(" not in call:
                raise ValueError(f"unexpected {api} site {site}")
            rows.append((api, site, ln, output[ln - 1][1]))
    return rows
