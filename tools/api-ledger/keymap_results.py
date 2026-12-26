"""Static virtual keys, scan codes and explicit modifier arrays in keymap-32."""

from hashlib import sha256


SOURCE = "545168b7acad14536b052f48a9c23e5378842fbba9afccb70141bcf918f0f9fd"
_TEXT = "dce117cd25b91bdc5b15ef54bca7da03b7b3c328387fd301210cadc7053a576e"
_RECORD = "641b79d9115473c75c263cea0924c787d9d497f3b18fed39acab3276f7f0e684"

# One observation per API and output line. Multiple modes of the same API
# stay together. The last group reports comparisons, not raw layout values.
GROUPS = (
    (1, 47, "vk ", ((39, "MapVirtualKeyA"), (40, "MapVirtualKeyW"), (40, "MapVirtualKeyExA"))),
    (48, 81, "scan ", ((44, "MapVirtualKeyA"), (45, "MapVirtualKeyExW"))),
    (82, 82, "type 9:", ((47, "MapVirtualKeyA"),)),
    (83, 98, "ToUnicode ", ((58, "ToUnicode"),)),
    (99, 99, "ToAscii B ", ((62, "ToAscii"),)),
    (100, 100, "ToAscii F2:", ((65, "ToAscii"),)),
    (101, 101, "ToUnicodeEx ", ((68, "ToUnicodeEx"),)),
    (102, 115, "VkKeyScanA ", ((72, "VkKeyScanA"), (72, "VkKeyScanW"), (72, "VkKeyScanExA"))),
    (116, 116, "VkKeyScanW ", ((73, "VkKeyScanW"),)),
    (117, 117, "VkKeyScanExW ", ((74, "VkKeyScanExW"),)),
    (118, 129, "layout key ", ((80, "MapVirtualKeyA"), (81, "ToUnicode"), (82, "VkKeyScanA"))),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed keymap source")
    if [n for n, _ in output] != list(range(1, 130)):
        raise ValueError("incomplete keymap recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _RECORD:
        raise ValueError("changed keymap observations")
    lines = source.splitlines()
    rows = []
    for start, end, label, sites in GROUPS:
        for ln, text in output[start - 1:end]:
            for site, name in sites:
                call = lines[site - 1]
                if name == "ToUnicode" and "tu(" in call:
                    call = lines[29]
                if name + "(" not in call or not text.startswith(label):
                    raise ValueError(f"unexpected key observation at {ln}")
                rows.append((name, site, ln, text))
    return rows
