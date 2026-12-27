"""Bind the printed E expressions of the x86 scratch-file probe."""

from hashlib import sha256
import re


SOURCE = "0f2fbb54930d8c6acf9fc4bf60cb72196d5771d163ad43b8628b0a5f8e5ce7fa"
_TEXT = "5e593ea7f762e4713eae912b712047ef5e51fee9295681721674f7579af60d66"
_OUTPUT = "7e185389c2db51288828cee6b1ba37618d5eef6f21a68fc2dbbc65edeea05043"


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed files source")
    if [ln for ln, _ in output] != list(range(1, 77)):
        raise ValueError("incomplete files recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _OUTPUT:
        raise ValueError("changed files recording")
    # The same expression can occur twice with different outcomes.
    # Only the printed expression and its own status belong in the ledger.
    sites = [(n, line.strip()[2:-2]) for n, line in enumerate(source.splitlines(), 1)
             if line.strip().startswith("E(")]
    replies = [(n, line) for n, line in output if " = " in line]
    if len(sites) != 44 or len(replies) != len(sites):
        raise ValueError("missing file operation")
    rows = []
    for (site, expression), (ln, text) in zip(sites, replies):
        label, result = text.rsplit(" = ", 1)
        if label.rstrip() != expression or not re.fullmatch(r"\d+ err \d+", result):
            raise ValueError(f"unexpected file operation at {ln}")
        api = expression.split("(", 1)[0]
        if api == "cf2":
            if 'CF2 cf2 = (CF2)GetProcAddress(GetModuleHandleA("kernel32.dll"), "CreateFile2");' not in source:
                raise ValueError("missing CreateFile2 binding")
            api = "CreateFile2"
        rows.append((api, site, ln, text))
    return rows
