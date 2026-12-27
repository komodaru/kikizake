"""Attribute successful TranslateCharsetInfo calls in the reviewed x86 transcript."""

import hashlib
import re

SOURCE = "4a74d3105233f2b1bb65342431edf8209f58302c6690ab50451bc6c61666eef4"
_C_TEXT = "b5ab6984a48eee8f2ca63c6c4be171cbf52f55907042fd5357fa859774137b1b"
_OUTPUT = "ffdee9b037691504d7e219d20fc143b65267405e080122b9a3b1b79ff4cea603"
# Each loop prints exactly once per input. The mixed signature and flags 7
# are separate calls and both return FALSE in this recording.
_GROUPS = (("charset", 22, 19), ("codepage", 27, 18),
           ("fontsig bit", 33, 32), ("fontsig 17|0", 39, 1),
           ("locale", 43, 16), ("flags 7", 47, 1))
_SUCCESS = re.compile(r"1 charset [0-9]+ acp [0-9]+ usb(?: [0-9a-f]+){4} csb(?: [0-9a-f]+){2}")


def bind(source, output):
    if hashlib.sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C_TEXT:
        raise ValueError("tci source changed")
    rows = list(output)
    sites = [(tag, line) for tag, line, count in _GROUPS for _ in range(count)]
    results = []
    for expected, ((tag, site), (number, text)) in enumerate(zip(sites, rows, strict=True), 1):
        label, _, status = text.partition(" = ")
        if type(number) is not int or number != expected or label.rpartition(" ")[0] != tag:
            raise ValueError("tci output order changed")
        if status == "0":
            continue
        if not _SUCCESS.fullmatch(status):
            raise ValueError("invalid tci result")
        results.append(("TranslateCharsetInfo", site, number, text))
    if hashlib.sha256("\n".join(t for _, t in rows).encode()).hexdigest() != _OUTPUT:
        raise ValueError("tci output changed")
    return results
