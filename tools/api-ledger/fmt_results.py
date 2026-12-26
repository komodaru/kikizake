"""FormatMessage calls in the x86 fmt recording."""

from hashlib import sha256


SOURCE = "5b0ab38fcafbfcc8177a4a88f109a64ca6e2b83c066105c488928ebbe211a629"
_TEXT = "5c094f912a6624a2418ce6e2b782d38c74d91c6de800ab17b6a7185a45c8aee8"
_MESSAGES = "2992803a339037768eb86ac6834c34d9686ed7ab652e054ac714a9793dccb660"


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed fmt source")
    if [n for n, _ in output] != list(range(1, 60)):
        raise ValueError("incomplete fmt recording")
    messages = output[:32]
    if sha256("\n".join(t for _, t in messages).encode()).hexdigest() != _MESSAGES:
        raise ValueError("changed FormatMessage observations")

    # For variadic helpers cite the call carrying the actual format and capacity.
    lines = source.splitlines()
    sites = [(i, "FormatMessageA", "fmt ") for i, s in enumerate(lines, 1)
             if s.strip().startswith("fa(")]
    sites.extend([(79, "FormatMessageA", "array "), (82, "FormatMessageA", "alloc "),
                  (84, "FormatMessageW", "fmtW "), (85, "FormatMessageW", "fmtW ")])
    sites.extend((i, "FormatMessageA", lines[i - 1].strip()[2:-2]) for i in range(89, 94))
    rows = []
    for (site, name, prefix), (ln, text) in zip(sites, messages, strict=True):
        if not text.startswith(prefix):
            raise ValueError(f"unexpected FormatMessage record at {ln}")
        rows.append((name, site, ln, text))
    return rows
