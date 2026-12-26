"""Reviewed x86 DirectShow observations from the synthetic AVI probe."""

import hashlib
import re


SOURCE = "3f6011c3f5e9abe10471e585b93a6a28a2c0f67c70ecaf2ff137565ba56a809c"
# SOURCE covers the capture inputs. Pin the C text separately so that the
# receiver types, IID arguments, control flow and printf sites stay reviewed.
_C_TEXT = "4736e62c9dcb809b4b5186090d265f3ad38fc75de918fa1725efaf73163e56dd"

# Output line, exact reply, then the sites supplying the reported fields.
# Some getters print only an output parameter. These rows witness the value,
# not an unprinted HRESULT. S_FALSE is kept verbatim for asynchronous changes.
_GRAPH = (
    (1, "create 00000000", 277),
    (3, "RenderFile 00000000", 281),
    (4, "GetDuration 00000000 20000000", 296),
    (5, "GetStopPosition 00000000 20000000", 298),
    (6, "GetCurrentPosition 00000000 0", 300),
    (7, "caps absolute 1 forwards 1 backwards 1 current 0 stop 1 duration 1", 302),
    (8, "time format media 1, IsFormatSupported media 00000000", 306, 307),
    (9, "get_Duration 2.000", 309),
    (10, "GetVideoSize 00000000 64x48", 314),
    (11, "get_AvgTimePerFrame 00000000 0.1000", 317),
    (12, "source 0 0 64 48 default 00000000", 320, 321),
    (14, "AutoShow -1", 327),
    (15, "Visible 0", 329),
    (16, "WindowStyle child 0 caption 1", 331),
    (17, "put_Owner 00000000", 338),
    (18, "put_WindowStyle 00000000", 339),
    (19, "SetWindowPosition 00000000", 340),
    (20, "window 10 10 128 96", 341),
    (21, "destination now 0 0 128 96", 343),
    (23, "SetNotifyWindow 00000000", 348),
    (24, "Pause 00000001", 352),
    (25, "GetState 00000000 1", 353),
    (26, "Visible after pause -1", 355),
    (28, "SetPositions 00000000 returned 7500000", 360),
    (32, "Run 00000000", 371),
    (33, "state 2", 372),
    (38, "position at the end 20000000", 380),
    (42, "Stop 00000000", 394),
    (45, "Run 00000001", 398),
    (47, "put_CurrentPosition 00000000", 403),
    (48, "get_CurrentPosition 1.000", 404),
    (49, "SetRate 00000000", 406),
    (50, "GetRate 2.00", 408),
    (52, "SetPositions with stop 00000000", 417),
    (55, "position at the stop 5000000", 423),
    (56, "put_Visible 00000000", 427),
    (57, "put_Owner 0 00000000", 428),
)

# Line numbers refer to the VMR7 block. Both invocations use the same
# function body, but lines 437 and 438 request different COM interfaces.
_VMR = (
    (59, "create 00000000", 153),
    (60, "AddFilter 00000000", 156),
    (62, "filter config 00000000", 162),
    (63, "GetRenderingMode 00000000 1", 166),
    (64, "SetRenderingMode 00000000", 168),
    (65, "GetRenderingMode now 00000000 2", 169),
    (66, "windowless control 00000000", 172),
    (67, "SetVideoClippingWindow 00000000", 175),
    (68, "GetNativeVideoSize before 00000000 0x0 0:0", 177),
    (69, "RenderFile 00000000", 179),
    # ours starts at 0 and can become 1 only inside a successful Next.
    (70, "our renderer among the filters 1", 186),
    # Ideal sizes, capture bit depth and timing depend on the host.
    (74, "GetAspectRatioMode 00000000 0", 196),
    (76, "SetVideoPosition dst 00000000", 202),
    (81, "SetAspectRatioMode 00000000", 210),
    (82, "GetAspectRatioMode now 00000000 1", 211),
    (87, "DisplayModeChanged 00000000", 252),
    (88, "SetBorderColor 00000000", 253),
    (89, "GetBorderColor 00000000 123456", 255),
    (90, "Run 00000000", 257),
)

_VMR7 = (
    (71, "GetNativeVideoSize 00000000 64x48 64:48", 189),
    (75, "GetVideoPosition 00000000 src 0 0 64 48 dst 0 0 0 0", 199),
    (77, "SetVideoPosition src 00000000", 204),
    (80, "GetVideoPosition now 00000000 src 0 0 32 24 dst 8 4 136 100", 208),
    (86, "RepaintVideo 00000000", 250),
)

_VMR9 = (
    (105, "GetNativeVideoSize 00000000 0x0 0:0", 189),
    (109, "GetVideoPosition 00000000 src 0 0 0 0 dst 0 0 0 0", 199),
    (114, "GetVideoPosition now 00000000 src 0 0 0 0 dst 8 4 136 100", 208),
    (117, "get_Visible 00000000", 219),
    (118, "GetVideoSize 00000000", 220),
)

_RECEIVERS = {
    "gb": "IGraphBuilder", "vmr": "IUnknown", "ef": "IEnumFilters",
    "ms": "IMediaSeeking", "mp": "IMediaPosition", "mc": "IMediaControl",
    "bv": "IBasicVideo", "vw": "IVideoWindow", "ev": "IMediaEventEx",
}


def _symbol(line, version):
    if " = CoCreateInstance(" in line:
        return "CoCreateInstance"
    # Line 186 contains another call (Release) after the Next comparison.
    call = re.search(r"\b(\w+)->lpVtbl->(\w+)\(\1(?=[,)])", line)
    if not call:
        raise ValueError("missing DirectShow invocation")
    receiver, method = call.groups()
    if receiver in ("fc", "wc"):
        interface = "IVMRFilterConfig" if receiver == "fc" else "IVMRWindowlessControl"
        if version == 9:
            interface += "9"
    elif receiver == "gb" and method == "AddFilter":
        interface = "IFilterGraph"
    else:
        interface = _RECEIVERS[receiver]
    return interface + "_" + method


def bind(source, output):
    text = source.replace("\r\n", "\n")
    if hashlib.sha256(text.encode("utf8")).hexdigest() != _C_TEXT:
        raise ValueError("unreviewed DirectShow source")
    lines = text.splitlines()
    if [ln for ln, _ in output] != list(range(1, 127)):
        raise ValueError("incomplete or unordered DirectShow capture")
    replies = dict(output)
    for number, marker in ((58, "released"), (92, "vmr7: released"), (126, "vmr9: released")):
        if replies[number] != marker:
            raise ValueError(f"incomplete DirectShow graph at line {number}")

    rows = []
    for version, offset, rules in ((0, 0, _GRAPH), (7, 0, _VMR + _VMR7),
                                   (9, 34, _VMR), (9, 0, _VMR9)):
        prefix = f"vmr{version}: " if version else ""
        for number, expected, *sites in rules:
            ln = number + offset
            result = replies[ln]
            if result != prefix + expected:
                raise ValueError(f"unexpected DirectShow reply at line {ln}")
            for site in sites:
                rows.append((_symbol(lines[site - 1], version), site, ln, result))
    return sorted(rows, key=lambda row: row[2])
