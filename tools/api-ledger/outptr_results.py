"""Bind only the unconditional OUT invocations of the published x86 probe."""

import hashlib
import re


SOURCE = "c4f1bca720bed70b23979dac33f754a215b3bc63e71e3d6d3f85e41e8dc46342"

# The golden src identifies the probe build. Pin the reviewed C separately:
# changing a guard, argument, comparison or the macro invalidates the mapping.
_C_SHA256 = "c00319a2f5d069d9a6d1b3721d58ed5c1ecc08a9fb151862536955addb5f5f46"
_OUT = re.compile(r'    OUT\("([^"]+)", (?:\(b = )?(\w+)\([^;]+, [^,;]+\);')

# These five calls print raw HRESULTs. The others print a BOOL, a positive
# length test, an equality-to-zero test, or a non-NULL allocation test.
_HRESULT = {"SHGetKnownFolderPath", "SHGetFolderLocation", "SHGetSpecialFolderLocation",
            "SHGetMalloc", "CoGetMalloc"}
_NULL = {"GetFullPathNameA dir file part", "GetQueuedCompletionStatus overlapped"}


def bind(source, output):
    normalized = source.replace("\r\n", "\n")
    if hashlib.sha256(normalized.encode()).hexdigest() != _C_SHA256:
        raise ValueError("unexpected outptr source")

    calls = []
    for line, statement in enumerate(normalized.splitlines(), 1):
        if not statement.startswith("    OUT("):
            continue
        match = _OUT.fullmatch(statement)
        if not match or match[1].split()[0] != match[2]:
            raise ValueError(f"unexpected outptr expression at line {line}")
        label, name = match.groups()
        ret = int(name not in _HRESULT)
        # On x86 half means the entire canary survived the call. The first
        # initialization succeeds without supplying a completed context.
        half = int(label == "InitOnceBeginInitialize context")
        reply = f"{label}: ret {ret} half {half} null {int(label in _NULL)}"
        calls.append((name, line, reply))

    # Secondary printf lines do not establish a separate successful call.
    # In particular, never export a context value or a SID.
    replies = [(ln, text) for ln, text in output if ": ret " in text]
    if len(calls) != 35 or len(replies) != len(calls):
        raise ValueError("outptr call/result count mismatch")
    rows = []
    previous = 0
    for (name, line, expected), (ln, text) in zip(calls, replies, strict=True):
        if ln <= previous or text != expected:
            raise ValueError(f"unexpected outptr reply at output line {ln}")
        rows.append((name, line, ln, text))
        previous = ln
    return rows
