"""Selected x86 smallapis replies for fixed inputs."""

from hashlib import sha256
import re


SOURCE = "0c08f829902e226f713fd1791d0745658f6c04d638e5f9ca5073ad7ede936b17"
_C = "52ab7e1a6c0bed43b247867098c761888ad3c7e194599666243ed4f71c5f2d3f"

# The offset is relative to the fixed ASCII input. No raw pointer, device
# inventory, ACP-dependent input, IME state or shell resources are recorded.
_SEARCH = (
    ("abcabcABC", -1, "abc", 6),
    ("abcabcABC", 6, "abc", 3),
    ("abcabcABC", 4, "abc", 3),
    ("abcabcABC", 3, "abc", 0),
    ("abcabcABC", 0, "abc", -1),
    ("abcabcABC", -1, "x", -1),
    ("abcabcABC", -1, "", -1),
    ("aXbX", -1, "x", 3),
)

_ERROR = ("GetLastError", 38)
_REPLIES = (
    (25, "GetClassDevs(none) a set", ("SetupDiGetClassDevsW", 66)),
    (26, "Enum(NULL set) 0 6", ("SetupDiEnumDeviceInfo", 70), _ERROR),
    (27, "Enum(NULL data) 0 259", ("SetupDiEnumDeviceInfo", 72), _ERROR),
    (28, "Enum(cbSize 0) 0 259", ("SetupDiEnumDeviceInfo", 74), _ERROR),
    (29, "Enum(0) 0 259", ("SetupDiEnumDeviceInfo", 77), _ERROR),
    (30, "Destroy 1", ("SetupDiDestroyDeviceInfoList", 78)),
    (31, "Destroy(NULL) 0 6", ("SetupDiDestroyDeviceInfoList", 80), _ERROR),
    (32, "CoInitializeSecurity before COM 800401f0", ("CoInitializeSecurity", 82)),
    (33, "CoInitializeSecurity 00000000", ("CoInitializeSecurity", 84)),
    (34, "CoInitializeSecurity again 80010119", ("CoInitializeSecurity", 85)),
    (35, "CoSetProxyBlanket(in-process) 80004002", ("CoSetProxyBlanket", 86)),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed smallapis source")
    if [ln for ln, _ in output] != list(range(1, 41)):
        raise ValueError("incomplete or reordered smallapis transcript")
    lines = source.splitlines()
    rows = []

    def reply(number, expected, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected smallapis reply at {ln}")
        for api, site in sites:
            if not re.search(r"\b" + api + r"\(", lines[site - 1]):
                raise ValueError(f"missing {api} at smallapis.c:{site}")
            rows.append((api, site, ln, text))

    for i, (value, last, find, offset) in enumerate(_SEARCH):
        if lines[42 + i].strip() != f'rstr("{value}", {last}, "{find}");':
            raise ValueError("unexpected search arguments")
        for index, (api, site) in enumerate((("StrRStrIA", 17), ("StrRStrIW", 22))):
            reply(2 * i + index + 1, f"{api}({value}, {last}, {find}) = {offset}", (api, site))
    for args in _REPLIES:
        reply(*args)
    return rows
